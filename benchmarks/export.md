# What does selecting two files save?

A developer needs to check a price calculation. The synthetic workspace contains the function, its test and 180 unrelated inventory rows. Both exports use the same [Windows v0.1.0 CLI](https://github.com/ziadkarem00/Context-Forge/releases/tag/v0.1.0), default redaction, Markdown format and default budget.

| Selection | Export bytes | Estimated tokens | Masked values |
| --- | ---: | ---: | ---: |
| All three files | 2,872 | 711 | 1 |
| Only price.py and test_price.py | 762 | 186 | 1 |

Selecting both Python files removed 2,110 bytes and 525 estimated tokens, including the change in tree and headers. Each estimate rounds the complete decoded export's Unicode scalar count divided by four up to the next integer. The tree contains multibyte characters, so dividing file bytes by four gives a different result. This heuristic does not measure model billing or throughput.

Run twice from the repository root with Python 3.10+ and the released executable.

```powershell
python benchmarks/export_case.py .\context-forge-cli.exe
```

The [script](export_case.py) creates LF-only inputs outside Git, calls the executable with and without repeated `--include` arguments, and checks the exact output hashes, sizes, CLI estimates and file contents. Both exports retain `api_key = "[REDACTED:API_KEY]"` instead of the generated dummy value. The assertion covers one pattern only. Inspect real bundles before sharing. The [scan timing benchmark](scan.py) measures a different operation.
