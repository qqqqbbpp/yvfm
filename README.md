# yvfm
Minimalistic UNIX file manager for the terminal

## Install
1. Download the latest binary from [releases page](https://github.com/qqqqbbpp/yvfm/releases/) and place it in `/usr/local/bin`
```console
wget https://github.com/qqqqbbpp/yvfm/releases/download/v0.1.0/yvfm
chmod +x yvfm
sudo mv yvfm /usr/local/bin/
```

2. Add the following line to your shell configuration (e.g. `~/.bashrc`)
```bash
alias yvfm='cd "$(/usr/local/bin/yvfm)"'
```
> [!WARNING]
> Change the path if you installed the program in a different directory

3. Reload your shell configuration or start a new shell session
```console
source ~/.bashrc
```

## Key bindings
| Key                                          | Description              |
| ---                                          | ---                      |
| <kbd>Ctrl+C</kbd>                            | Exit                     |
| <kbd>↑</kbd> / <kbd>Mouse wheel up</kbd>     | Move cursor up           |
| <kbd>↓</kbd> / <kbd>Mouse wheel down</kbd>   | Move cursor down         |
| <kbd>→</kbd> / <kbd>Left mouse button</kbd>  | Go to selected directory |
| <kbd>←</kbd> / <kbd>Right mouse button</kbd> | Go to parent directory   |
| <kbd>Characters</kbd>                        | Search                   |
| <kbd>⌫</kbd>                                | Remove character         |