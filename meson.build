project('cli-skeleton', 'rust',
  version : '0.1.0',
  default_options : ['buildtype=debugoptimized'])

# trigger dependency resolution and apply dependency features in Cargo.toml.
cargo = import('rust').workspace()
cargo.package().executable(install: true)
