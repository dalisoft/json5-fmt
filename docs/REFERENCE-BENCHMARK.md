| Command                                                            |    Mean [ms] | Min [ms] | Max [ms] |     Relative |
| :----------------------------------------------------------------- | -----------: | -------: | -------: | -----------: |
| `bun run biome check tests/files`                                  |   65.6 ± 3.1 |     61.9 |     86.1 | 16.82 ± 1.89 |
| `bun run oxfmt tests/files`                                        | 236.4 ± 11.2 |    221.8 |    283.0 | 60.60 ± 6.81 |
| `bun run prettier -c tests/files`                                  | 247.6 ± 13.2 |    231.5 |    312.7 | 63.45 ± 7.31 |
| `./node_modules/@biomejs/cli-darwin-arm64/biome check tests/files` |   16.3 ± 3.3 |     14.7 |     48.5 |  4.17 ± 0.95 |
| `./packages/json5-fmt-rs/target/release/json5-fmt tests/files`     |    3.9 ± 0.4 |      3.3 |      6.0 |         1.00 |
