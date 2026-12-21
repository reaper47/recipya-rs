# AI model comparison

Goal of the document...

## Anthropic models

| Model                     | Price per 1M tokens (input, USD) | Price per 1M tokens (output, USD) | Approximate cost per recipe, one image (USD) | Extraction time | Free tier | Result |
|---------------------------|----------------------------------|-----------------------------------|----------------------------------------------|-----------------|-----------|--------|
| claude-fable-5-2          | $8                               | $40                               |                                              |                 | no        |        |
| claude-haiku-5-5          | $0.10                            | $0.50                             |                                              |                 | no        |        |
| claude-sonnet-5-5         | $2                               | $10                               |                                              |                 | no        |        |
| claude-opus-5-5           | $4                               | $20                               |                                              |                 | no        |        |
| claude-fable-5-1          | $10                              | $50                               |                                              |                 | no        |        |
| claude-opus-5             | $5                               | $25                               |                                              |                 | no        |        |
| claude-sonnet-5           | $2                               | $10                               |                                              |                 | no        |        |
| claude-fable-5            | $10                              | $50                               |                                              |                 | no        |        |
| claude-opus-4-8           | $5                               | $25                               |                                              |                 | no        |        |
| claude-opus-4-7           | $5                               | $25                               |                                              |                 | no        |        |
| claude-sonnet-4-6         | $3                               | $15                               |                                              |                 | no        |        |
| claude-opus-4-6           | $5                               | $25                               |                                              |                 | no        |        |
| claude-opus-4-5-20251101  | $5                               | $25                               |                                              |                 | no        |        |
| claude-haiku-4-5-20251001 | $1                               | $5                                | = 2.00¢                                      | 8-12s           | no        | ok     |

Last updated: December 2026

Source: https://platform.claude.com/docs/en/models/overview#all-models

## Gemini models

| Model                 | Price per 1M tokens (input, USD) | Price per 1M tokens (output, USD) | Approximate cost per recipe, one image (USD) | Extraction time | Free tier | Result |
|-----------------------|----------------------------------|-----------------------------------|----------------------------------------------|-----------------|-----------|--------|
| gemini-3.1-flash-lite | $0.25                            | $1.50                             | 0.30¢ (input) + 0.08¢ (output) = 0.38¢       | 3-10s           | yes       | great  |
| gemini-3.5-flash      | $1.50                            | $9.00                             | 1.88¢ (input) + 2.25¢ (output) = 4.13¢       | 30-50s          | yes       | great  |
| gemini-3.5-flash-lite | $0.30                            | $2.50                             | 0.39¢ (input) + 0.06¢ (output) = 0.45¢       | 10-20s          | yes       | great  |
| gemini-3.6-flash      | $1.50                            | $0.15                             | 3.25¢ (input) + 2.25¢ (output) = 5.50¢       | 30-40s          | yes       | great  |
| gemini-3.7-flash      | $1.50                            | $0.15                             | 2.10¢ (input) + 11.63¢ (output) = 13.73¢     | 2-3 minutes     | yes       | great  |
| gemini-3.8-flash      | $1.50                            | $0.15                             | 0.02¢ (input) + 6.00¢ (output) = 6.20¢       | 2-3 minutes     | yes       | great  |
| gemini-4-argon        | $4.00                            | $20.00                            |                                              |                 | no        |        |
| gemini-4-carbon       | $4.00                            | $20.00                            |                                              |                 | no        |        |
| gemini-4-hydrogen     | $1.50                            | $7.50                             |                                              |                 | yes       |        |
| gemini-4-neon         | $3.00                            | $15.00                            |                                              |                 | no        |        |
| gemini-4-helium       | $1.50                            | $7.50                             |                                              |                 | yes       |        |

Last updated: December 2026

Sources:
- https://aistudio.google.com/docs/pricing
- https://cloud.google.com/model-garden/pricing

## Reference image

The following image is used as the benchmarking control.

![Handwritten recipe image](./screenshots/ai-model-comparison/reference.jpeg)
