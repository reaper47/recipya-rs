# Roadmap

This document gives you a rough idea of the work planned ahead for Recipya. The software's current version is `nightly`. There will be no 0.X.Y release.

## v1.0.0

### Features

#### Recipes

- [x] Add structured data to /recipes/{id}
- [x] Implement PDF file type
- [x] Implement OCR
- [x] Discard images that are the same on fetch

#### Cookbook

- [ ] Implement cookbooks

#### Shopping Lists

- [x] Export grocery list by selecting multiple recipes

#### Language 

- [x] Implement i18n

#### Other

- [x] Set app icon from settings

### Maintenance

- [x] Move function validations to the type system
- [x] Add benchmarks
- [x] Prevent importing from multiple sources at the same time
- [x] Accept importing multiple files for the same application
- [x] Review and fix scraper websites

## v1.1.0

### Features

#### Authentication

- [ ] LDAP/OIDC integration

#### Recipes

- [ ] Develop the scraper
- [ ] Add option to scale entire recipe
- [ ] Extract multiple images when adding recipe via URL
- [ ] Add tags & icons for special diets

#### Shopping List

- [ ] Create contacts
- [ ] Support sending SMS
- [ ] Implement upload to apps

### Maintenance

- [ ] Don't allow changing of units of measurement in recipes when changing servings
- [ ] Add queueing/retry for website import
- [ ] Update htmx to version 4.0

### Improvements

- [ ] Improve bold ingredients in instructions algorithm

## v1.2.0

### Features

#### Artificial Intelligence

- [ ] Integrate Ollama API
- [ ] Integrate ComfyUI to generate default images

#### Recipes 

- [ ] Nutrition breakdown
- [ ] Import recipes from video URL
- [ ] Add conversion to weight
- [ ] Dynamic measurement conversion
- [ ] Possibility to add images to the instructions

#### Other 

- [ ] Support unraid

## v1.3.0

### Features 

#### API

- [ ] Create the Recipya REST API

#### Recipes 

- [ ] Support more nutritional databases
- [ ] Share recipes across accounts
- [ ] Offer finer control over the measurement system
- [ ] Offer ingredient substitutes

#### Meal Planning 

- [ ] Implement the meal planner

## v1.4.0

### Features 

- [ ] Make Windows Installer
- [ ] Migrate away from Tailwindcss to modern CSS
