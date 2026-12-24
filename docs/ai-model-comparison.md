# AI model comparison

This document compares AI models across supported providers for handwritten recipe extraction, evaluating pricing, speed, and accuracy.

## Scoring system

| Score    | Label     | Meaning              |
|----------|-----------|----------------------|
| 95-100   | Excellent | Usable without edits |
| 85-94    | Good      | Minor fixes needed   |
| 70-84    | Fair      | Needs review         |
| below 70 | Poor      | Not usable           |

## Recommendation

For the best balance of quality, cost and speed, use `gemma4:31b` on Ollama Cloud. It scored excellent and was both the cheapest model tested and the fastest of the models that scored `excellent`. You can also run it locally with [Ollama](https://ollama.com/) to avoid paying for Ollama Cloud.

| If you want        | Model to use          | Provider     | Cost per recipe (USD) | Extaction time  | Score     |
|--------------------|-----------------------|--------------|----------------------:|----------------:|-----------|
| Best overall       | gemma4:31b            | Ollama Cloud |                 0.18¢ |              7s | Excellent |
| Runner-up          | claude-haiku-5-5      | Anthropic    |                 0.35¢ |             15s | Excellent |
| A free tier        | gemini-3.5-flash-lite | Gemini       |                 0.45¢ |          10-20s | Excellent |
| Free with speed    | gemini-3.1-flash-lite | Gemini       |                 0.38¢ |           3-10s | Good      |

These results come from a single handwritten reference image. Test your chosen model on your own recipes before relying on it.

## Models

### Anthropic

| Model                     | Price per 1M tokens (input, USD) | Price per 1M tokens (output, USD) | Approximate cost per recipe, one image (USD) | Extraction time | Free tier | Score     |
|---------------------------|----------------------------------|-----------------------------------|----------------------------------------------|-----------------|-----------|-----------|
| claude-sonnet-5-6         | $2                               | $10                               | 4.61¢ (input) + 0.98¢ = 5.60¢                | 12s             | no        | excellent |  
| claude-opus-5-6           | $4                               | $20                               | 9.23¢ (input) + 1.10¢ = 10.33¢               | 10s             | no        | excellent |
| claude-fable-5-2          | $8                               | $40                               | 18.45¢ (input) + 6.84¢ = 25.29¢              | 55s             | no        | excellent |
| claude-haiku-5-5          | $0.10                            | $0.50                             | 0.23¢ (input) + 0.12¢ = 0.35¢                | 15s             | no        | excellent |
| claude-sonnet-5-5         | $2                               | $10                               | 4.61¢ (input) + 2.0¢ = 6.61¢                 | 18s             | no        | excellent |
| claude-opus-5-5           | $4                               | $20                               | 9.23¢ (input) + 2.78¢ = 12.01¢               | 16s             | no        | excellent |
| claude-fable-5-1          | $10                              | $50                               | 23.06¢ (input) + 5.13¢ = 28.19¢              | 18s             | no        | excellent |
| claude-opus-5             | $5                               | $25                               | 11.53¢ (input) + 3.47¢ = 15.00¢              | 18s             | no        | excellent |
| claude-sonnet-5           | $2                               | $10                               | 4.61¢ (input) + 1.65¢ = 6.26¢                | 20s             | no        | good      |
| claude-fable-5            | $10                              | $50                               | 23.06¢ (input) + 7.87¢ = 30.93¢              | 23s             | no        | excellent |
| claude-opus-4-8           | $5                               | $25                               | 11.53¢ (input) + 1.36¢ = 12.89¢              | 13s             | no        | good      |
| claude-opus-4-7           | $5                               | $25                               | 11.53¢ (input) + 1.40¢ = 12.93¢              | 15s             | no        | good      |
| claude-sonnet-4-6         | $3                               | $15                               | 4.42¢ (input) + 0.59¢ = 5.01¢                | 16s             | no        | good      |
| claude-opus-4-6           | $5                               | $25                               | 7.38¢ (input) + 0.99¢ = 8.37¢                | 17s             | no        | good      |
| claude-opus-4-5-20251101  | $5                               | $25                               | 7.38¢ (input) + 0.99¢ = 8.37¢                | 15s             | no        | good      |
| claude-haiku-4-5-20251001 | $1                               | $5                                | 1.48¢ (input) + 0.18¢ = 1.66¢                | 10s             | no        | fair      |

Last updated: December 2026

Pricing: https://platform.claude.com/docs/en/models/overview#all-models

### DeepSeek

| Model          | Price per 1M tokens (input, USD) | Price per 1M tokens (output, USD) | Approximate cost per recipe, one image (USD) | Extraction time | Free tier | Score |
|----------------|----------------------------------|-----------------------------------|----------------------------------------------|-----------------|-----------|-------|
| deepseek-flash | $0.3                             | $1.2                              | 0.68¢ (input) + 0.18¢ = 0.86¢                | 8-12s           | no        | good  |

Last updated: December 2026

Pricing: https://api-docs.deepseek.com/quick_start/pricing/

### Fireworks

I am unable to verify this provider because I am unable to add my credit card.

### Gemini

| Model                 | Price per 1M tokens (input, USD) | Price per 1M tokens (output, USD) | Approximate cost per recipe, one image (USD) | Extraction time | Free tier | Score     |
|-----------------------|----------------------------------|-----------------------------------|----------------------------------------------|-----------------|-----------|-----------|
| gemini-3.1-flash-lite | $0.25                            | $1.50                             | 0.30¢ (input) + 0.08¢ (output) = 0.38¢       | 3-10s           | yes       | good      |
| gemini-3.5-flash      | $1.50                            | $9.00                             | 1.88¢ (input) + 2.25¢ (output) = 4.13¢       | 30-50s          | yes       | excellent |
| gemini-3.5-flash-lite | $0.30                            | $2.50                             | 0.39¢ (input) + 0.06¢ (output) = 0.45¢       | 10-20s          | yes       | excellent |
| gemini-3.6-flash      | $1.50                            | $0.15                             | 3.25¢ (input) + 2.25¢ (output) = 5.50¢       | 30-40s          | yes       | excellent |
| gemini-3.7-flash      | $1.50                            | $0.15                             | 2.10¢ (input) + 11.63¢ (output) = 13.73¢     | 2-3m            | yes       | excellent |
| gemini-3.8-flash      | $1.50                            | $0.15                             | 0.02¢ (input) + 6.00¢ (output) = 6.02¢       | 2-3m            | yes       | excellent |
| gemini-4-argon        | $4.00                            | $20.00                            | model not tested                             | N/A             | no        | N/A       |
| gemini-4-carbon       | $4.00                            | $20.00                            | model not tested                             | N/A             | no        | N/A       |
| gemini-4-hydrogen     | $1.50                            | $7.50                             | 1.95¢ (input) + 3.00¢ (output) = 4.95¢       | 1-2m            | yes       | excellent |
| gemini-4-neon         | $3.00                            | $15.00                            | model not tested                             | N/A             | no        | N/A       |
| gemini-helium         | $1.50                            | $7.50                             | 2.55¢ (input) + 3.75¢ (output) = 6.30¢       | 20s             | yes       | excellent |

Last updated: December 2026

Pricing:
- https://aistudio.google.com/docs/pricing
- https://cloud.google.com/model-garden/pricing

### GitHub Copilot

GitHub copilot calls models that have already been tested.

### llama.cpp

Performance depends on the models you have downloaded and configured for your llama.cpp instance.

### Ollama

Performance depends on the models you have downloaded and configured for your Ollama instance.

### Ollama Cloud

| Model                         | Price per 1M tokens (input, USD) | Price per 1M tokens (output, USD) | Approximate cost per recipe, one image (USD) | Extraction time | Free tier | Score     |
|-------------------------------|----------------------------------|-----------------------------------|----------------------------------------------|-----------------|-----------|-----------|
| deepseek-v4.1-flash           | $0.30                            | $1.20                             | 0.39¢ (input) + 0.15¢ (output) = 0.54¢       | 9s              | no        | good      |
| deepseek-v4.1-flash:1017      | $0.30                            | $1.20                             | 0.39¢ (input) + 0.15¢ (output) = 0.54¢       | 10              | no        | good      |
| gemma4:31b                    | $0.14                            | $0.40                             | 0.17¢ (input) + 0.01¢ (output) = 0.18¢       | 7s              | no        | excellent |
| glm-5.4                       | $1.40                            | $4.40                             | 2.70¢ (input) + 1.49¢ (output) = 4.19¢       | 21s             | no        | good      |
| glm-5.3-flash                 | $0.15                            | $0.50                             | 0.29¢ (input) + 0.58¢ (output) = 0.87¢       | 55s             | no        | good      |
| hy4                           | $0.834                           | $2.501                            | 1.34¢ (input) + 5.12¢ (output) = 6.47¢       | 2m35s           | no        | good      |
| inkling-2-small               | $0.30                            | $1.00                             | 0.76¢ (input) + 0.50¢ (output) = 1.26¢       | 14s             | no        | good      |
| kimi-k3.1-pro                 | $2.00                            | $10.00                            | 5.32¢ (input) + 6.53¢ (output) = 11.85¢      | 55s             | no        | good      |
| kimi-k3                       | $3.00                            | $15.00                            | 7.98¢ (input) + 5.28¢ (output) = 13.26¢      | 32s             | no        | good      |
| kimi-k2.7-code                | $0.95                            | $4.00                             | 1.43¢ (input) + 1.69¢ (output) = 3.12¢       | 28s             | no        | good      |
| kimi-k2.6                     | $0.95                            | $4.00                             | 1.43¢ (input) + 0.50¢ (output) = 1.93¢       | 1m15s           | no        | good      |
| mimo-v2.6-flash               | $0.14                            | $0.28                             | 0.28¢ (input) + 0.01¢ (output) = 0.29¢       | 11s             | no        | good      |
| mimo-v2.6-pro                 | $0.435                           | $0.87                             | 0.86¢ (input) + 0.01¢ (output) = 0.87¢       | 11s             | no        | good      |
| minimax-m3.1-flash            | $0.15                            | $0.60                             | 0.23¢ (input) + 0.11¢ (output) = 0.34¢       | 13s             | no        | good      |
| minimax-m3                    | $0.60                            | $2.40                             | 0.93¢ (input) + 0.25¢ (output) = 1.18¢       | 10s             | no        | good      |
| mistral-large-4               | $0.70                            | $2.10                             | 0.94¢ (input) + 1.13¢ (output) = 2.07¢       | 48s             | no        | good      |
| muse-spark-open               | $1.25                            | $4.25                             | 1.93¢ (input) + 1.71¢ (output) = 3.64¢       | 22s             | no        | excellent |

Last updated: December 2026

Pricing: https://ollama.com/pricing

### oMLX

Performance depends on the models you have downloaded and configured for your oMLX instance.

### OpenAI

| Model         | Price per 1M tokens (input, USD) | Price per 1M tokens (output, USD) | Approximate cost per recipe, one image (USD) | Extraction time | Free tier | Score     |
|:--------------|---------------------------------:|----------------------------------:|---------------------------------------------:|----------------:|:---------:|----------:|
| gpt-4.1       |                             2.00 |                              8.00 | 2.43¢ (input) + 0.24¢ (output) = 2.67¢       | 12s             |    no     | excellent |
| gpt-4.1-mini  |                             0.40 |                              1.60 | 0.66¢ (input) + 0.04¢ (output) = 0.70¢       | 13s             |    no     | fair      |
| gpt-4o        |                             2.50 |                             10.00 | 3.04¢ (input) + 0.23¢ (output) = 3.30¢       | 12s             |    no     | excellent |
| gpt-4o-mini   |                             0.15 |                              0.60 | 1.48¢ (input) + 0.02¢ (output) = 1.50¢       | 15s             |    no     | good      |
| gpt-5.1       |                             1.25 |                             10.00 | 1.54¢ (input) + 0.32¢ (output) = 1.86¢       | 12s             |    no     | excellent |
| gpt-5.2       |                             1.75 |                             14.00 | 0.26¢ (input) + 0.43¢ (output) = 0.69¢       | 13s             |    no     | good      |
| gpt-5.2-pro   |                            21.00 |                            168.00 | 45.28¢ (input) + 20.18¢ (output) = 65.46¢    | 1m              |    no     | good      |
| gpt-5.3-codex |                             1.75 |                             14.00 | 2.64¢ (input) + 0.39¢ (output) = 3.03¢       | 10s             |    no     | good      |
| gpt-5.4       |                             2.50 |                             15.00 | 3.59¢ (input) + 0.46¢ (output) = 4.04¢       | 11s             |    no     | good      |
| gpt-5.4-mini  |                             0.75 |                              4.50 | 1.08¢ (input) + 0.12¢ (output) = 1.20¢       | 8s              |    no     | good      |
| gpt-5.4-nano  |                             0.20 |                              1.25 | 0.29¢ (input) + 0.03¢ (output) = 0.32¢       | 10s             |    no     | poor      |
| gpt-5.4-pro   |                            30.00 |                            180.00 | 43.07¢ (input) + 90.88¢ (output) = $1.33     | 5m              |    no     | good      |
| gpt-5.5       |                             5.00 |                             30.00 | 11.64¢ (input) + 2.47¢ (output) = 14.11¢     | 17s             |    no     | excellent |
| gpt-5.5-pro   |                            30.00 |                            180.00 | 69.83¢ (input) + 102¢ (output) =  $1.72      | 5m              |    no     | good      |
| gpt-5.6-luna  |                             0.20 |                              1.20 | 0.52¢ (input) + 0.21¢ (output) = 0.73¢       | 22s             |    no     | good      |
| gpt-5.6-sol   |                             5.00 |                             30.00 | 12.89¢ (input) + 3.27¢ (output) = 16.14¢     | 14s             |    no     | good      |
| gpt-5.6-terra |                             2.00 |                             12.00 | 5.15¢ (input) + 0.99¢ (output) = 6.14 ¢      | 18s             |    no     | good      |
| gpt-6-astra   |                            10.00 |                             50.00 | 25.72¢ (input) + 2.48¢ (output) = 28.20¢     | 15s             |    no     | excellent |
| gpt-6-luna    |                             0.10 |                              0.50 | 0.26¢ (input) + 0.06¢ (output) = 0.32¢       | 16s             |    no     | good      |
| gpt-6-sol     |                             2.00 |                             10.00 | 5.14¢ (input) + 1.13¢ (output) = 6.27¢       | 16s             |    no     | good      |
| gpt-6.1-sol   |                             2.00 |                             10.00 | 5.14¢ (input) + 0.67¢ (output) = 5.81¢       | 19s             |    no     | excellent |
| gpt-6.1-terra |                             1.00 |                              5.00 | 2.57¢ (input) + 0.35¢ (output) = 2.92¢       | 18s             |    no     | excellent |
| gpt-6.2-astra |                             8.00 |                             40.00 | 20.58¢ (input) + 1.52¢ (output) = 22.10¢     | 12s             |    no     | excellent |
| gpt-6.2-sol   |                             2.00 |                             10.00 | 5.14¢ (input) + 0.44¢ (output) = 5.58¢       | 13s             |    no     | excellent |
| gpt-6.3-astra |                             8.00 |                             40.00 | 20.58¢ (input) + 1.40¢ (output) = 21.98¢     | 14s             |    no     | excellent |

Last updated: December 2026

Pricing: https://developers.openai.com/api/docs/pricing

### Together

I am unable to verify this provider because I need to buy a minimum of $25 worth of credits.

### xAI

| Model                        | Price per 1M tokens (input, USD) | Price per 1M tokens (output, USD) | Approximate cost per recipe, one image (USD) | Extraction time | Free tier | Score     |
|------------------------------|----------------------------------|-----------------------------------|----------------------------------------------|-----------------|-----------|-----------|
| grok-4.7                     | $2.00                            | $6.00                             | 7.46¢ (input) + 0.20¢ (output) = 7.66¢       | 5m              | no        | excellent |
| grok-4.6                     | $2.00                            | $6.00                             | 4.38¢ (input) + 0.20¢ (output) = 4.58¢       | 1m              | no        | excellent |
| grok-4.5                     | $2.00                            | $6.00                             | 3.64¢ (input) + 0.20¢ (output) = 3.84¢       | 45s             | no        | excellent |
| grok-4.3                     | $1.25                            | $2.50                             | 1.78¢ (input) + 0.08¢ (output) = 1.86¢       | 28s             | no        | fair      |
| grok-4.20-0309-reasoning     | $1.25                            | $2.50                             | 2.48¢ (input) + 0.07¢ (output) = 2.55¢       | 50s             | no        | excellent |
| grok-4.20-0309-non-reasoning | $1.25                            | $2.50                             | 1.61¢ (input) + 0.07¢ (output) = 1.68¢       | 9s              | no        | fair      |

Last updated: December 2026

Pricing: https://grok.com/dashboard/models

## Reference image

The following image is used as the benchmarking control. The results above does not reflect all possible images and writings.

![Handwritten recipe image](./screenshots/ai-model-comparison/reference.jpeg)
