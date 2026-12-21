use std::sync::Arc;

use diesel::sql_types::{BigInt, Text};
use diesel::{
    Connection, ConnectionError, ConnectionResult, QueryableByName, RunQueryDsl, sql_query,
};
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::{AsyncDieselConnectionManager, ManagerConfig, bb8};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use futures_util::FutureExt;
use postgres_rustls::MakeTlsConnector;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use rustls::{ClientConfig, RootCertStore};
use tokio_postgres::{Config, NoTls};
use tokio_rustls::TlsConnector;

pub type PgConn = AsyncPgConnection;
pub type PgPooledConn<'a> = bb8::PooledConnection<'a, PgConn>;
pub type PgPool = bb8::Pool<PgConn>;

/// The path to the migration files to embed into the binary.
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("src/migrations");

/// A wrapper around a `PostgreSQL` connection pool (`PgPool`).
#[derive(Clone)]
pub struct DbPool(pub PgPool);

impl DbPool {
    /// Asynchronously retrieves a pooled connection from the pool.
    pub async fn get(&self) -> Result<PgPooledConn<'_>, bb8::RunError> {
        self.0.get().await
    }
}

/// Creates and initializes a `PostgreSQL` connection pool.
pub async fn make_db_pool(
    database_url: &str,
    apply_migrations: bool,
) -> Result<DbPool, bb8::RunError> {
    let mut config = ManagerConfig::<PgConn>::default();
    config.custom_setup = Box::new(move |url| {
        let url = url.to_owned();
        async move { establish(&url, apply_migrations).await }.boxed()
    });

    let manager = AsyncDieselConnectionManager::<PgConn>::new_with_config(database_url, config);
    let pool = bb8::Pool::builder().max_size(20).build(manager).await?;
    Ok(DbPool(pool))
}

#[derive(QueryableByName, Debug)]
struct CountResult {
    #[diesel(sql_type = BigInt)]
    count: i64,
}

/// Creates a new database if it doesn't already exist.
///
/// # Panics
///
/// Panics if:
/// - Unable to establish a connection to the database using the provided URL
///
/// # Errors
///
/// Returns an error if:
/// - The database existence check fails
/// - The database creation fails
pub fn create_database_if_not_exists(
    db_url: &str,
    db_name: &str,
) -> Result<(), diesel::result::Error> {
    let db_url = format!("{db_url}/{db_name}");

    let conn = &mut diesel::PgConnection::establish(&db_url)
        .unwrap_or_else(|err| panic!("Error connecting to {db_url}: {err}"));

    let res = sql_query("SELECT COUNT(*) as count FROM pg_database WHERE datname = $1")
        .bind::<Text, _>(db_name)
        .get_result::<CountResult>(conn);

    match res {
        Ok(row) if row.count > 0 => {
            println!("Connected to database");
            Ok(())
        }
        Ok(_) => {
            println!("Database '{db_name}' does not exist, creating it");

            sql_query(format!("CREATE DATABASE {db_name}"))
                .execute(conn)
                .inspect(|_| println!("Connected to database"))
                .map(|_| ())
                .map_err(|err| {
                    eprintln!("Failed to create database '{db_name}': {err}");
                    err
                })
        }
        Err(err) => {
            eprintln!("Error checking database existence: {err}");
            Err(err)
        }
    }
}

/// Establishes a connection to the `PostgreSQL` database and applies migrations.
async fn establish(
    database_url: &str,
    apply_migrations: bool,
) -> ConnectionResult<AsyncPgConnection> {
    if apply_migrations {
        diesel::PgConnection::establish(database_url)
            .expect("error connecting to database")
            .run_pending_migrations(MIGRATIONS)
            .unwrap_or_else(|err| {
                panic!("migrations should have been applied for {database_url}: {err}")
            });
    }

    if database_url.contains("localhost") || database_url.contains("host.docker.internal") {
        let (client, connection) =
            tokio_postgres::connect(database_url, NoTls)
                .await
                .map_err(|err| {
                    ConnectionError::BadConnection(format!(
                        "Error connection to {database_url}: {err}"
                    ))
                })?;

        tokio::spawn(async move {
            if let Err(err) = connection.await {
                eprintln!("connection error; {err}");
            }
        });

        AsyncPgConnection::try_from(client).await
    } else {
        let pg_cert = include_bytes!("../../../pg_cert.pem");

        let mut root_cert_store = RootCertStore::empty();
        for cert in CertificateDer::pem_slice_iter(pg_cert) {
            let cert = cert.map_err(|err| {
                ConnectionError::BadConnection(format!("Invalid PEM certificate: {err}"))
            })?;
            root_cert_store.add(cert).map_err(|err| {
                ConnectionError::BadConnection(format!("Invalid root certificate: {err}"))
            })?;
        }

        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let client_config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|err| ConnectionError::BadConnection(format!("TLS config error: {err}")))?
            .with_root_certificates(root_cert_store)
            .with_no_client_auth();

        let connector = TlsConnector::from(Arc::new(client_config));
        let tls = MakeTlsConnector::new(connector);

        let config: Config = database_url
            .parse()
            .map_err(|err| ConnectionError::BadConnection(format!("Invalid DB URL: {err}")))?;

        let (client, connection) = config.connect(tls).await.map_err(|err| {
            ConnectionError::BadConnection(format!("Error connecting to Postgres: {err}"))
        })?;

        tokio::spawn(async move {
            if let Err(err) = connection.await {
                eprintln!("connection error; {err}");
            }
        });

        AsyncPgConnection::try_from(client).await
    }
}
