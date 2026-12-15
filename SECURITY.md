# Security

We read terminal schemes and configuration as data. We do not run their commands,
load wallpaper or send schemes to a service. A file that changes the terminal,
reads unrelated data or makes the parser consume excessive resources is in scope.

> [!WARNING]
> Report a vulnerability privately to [security@zacess.com](mailto:security@zacess.com).
> Include the affected version, operating system and a minimal scheme without secrets.

For ordinary pairing errors see [support](SUPPORT.md). The [organisation security
policy](https://github.com/zacesshq/.github/blob/main/SECURITY.md) covers the wider process.

## Test inputs and reports

Use local test pages with synthetic data. Reports and screenshots can include selectors,
paths and page content. Keep them private when testing real documents. The [Action](ACTION.md)
only uploads SARIF when explicitly enabled. Use trusted code for jobs with write access.
