# HCL parser to Json

Convert any HCL file (HashiCorp Terraform) to JSON format.

## Install

### Plaftform X86_64:

```bash
sudo cp binary/X86_64/hclparser /usr/local/bin/.
chmod +x /usr/local/bin/hclparser
```

### Plaftform arm64 (aarch64):

```bash
sudo cp binary/aarch64/hclparser /usr/local/bin/.
chmod +x /usr/local/bin/hclparser
```

## Usage

```bash
hclparser -f [hcl file path]
```

## Licence

MIT: <https://mit-license.org/>

Reference : [hcl-rs crate](https://docs.rs/hcl-rs/latest/hcl/)

## Author

DHENRY for Mytinydc.com
