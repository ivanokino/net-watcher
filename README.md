# net-watcher 
ebpf monitoring program with GUI and handler on rust


## high level architecture 

```text
 
+--------------------------------------------------------+
|              tracepoints (ebpf.c)                      |
|                     |                                  |
|                     v                                  |
|                [ringbuffs]                             |
+--------------------------------------------------------+
                     |                         
                     |
                     |           
                     V             
      +-----------------------------------+
      |            handler.rs (root)      |
      +-----------------------------------+<-------+
        |   (127.0.0.1:8085)        ^              |
        |                           |              |   (127.0.0.1:8086)
        v                           |              v
      +-----------------------------------+      +-------------+
      |         main.rs (not root, GUI)   |      | /proc/<pid>/|
      +-----------------------------------+      +-------------+
                                                   read by the
                                                   handler on request
```


## Requirements

* Linux Kernel: >= 5.8 with BTF (`/sys/kernel/btf/vmlinux` must exist)
* Toolchain: `clang`, `bpftool`, `libbpf`, `make`
* Rust: `cargo`, `rustc`
* Permissions: Root / `sudo` access (for BPF loading)

## Installation

### 1. System dependencies

**Debian / Ubuntu**
```bash
sudo apt update
sudo apt install clang llvm libbpf-dev make linux-tools-common linux-tools-$(uname -r)
```
> If `linux-tools-$(uname -r)` is not found use linux-tools-generic` instead

**Fedora**
```bash
sudo dnf install clang llvm libbpf-devel bpftool make
```

**Arch Linux**
```bash
sudo pacman -S clang llvm libbpf bpf make
```

### 2. Rust

Install the toolchain via [rustup](https://rustup.rs). It includes both `cargo` and `rustc`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 3. Verify

```bash
uname -r                    # >= 5.8
ls /sys/kernel/btf/vmlinux  # must exist
clang --version && bpftool version && make --version && cargo --version
```
## Usage

```bash
make          # release build -> app/
make dev      # debug build -> app/
make run      # load eBPF, build release, start netwatcher_handler + netwatcher_main
make run_dev  # same, debug build
make clean    # remove app/, pinned BPF objects, stop running processes
./scrip


chmod +x scripts/*.sh          
./scripts/run_from_app.sh      # clean old state, load eBPF, start handler (root) + GUI
./scripts/clear_bpf.sh         # unload eBPF and stop the handler

```

