.PHONY: all dev run run_dev clean

all:
	clang -g -target bpf -c src/backend/ebpf.c -o ebpf.o
	
	cargo build --release
	rm -fr app/
	mkdir -p app
	cp target/release/netwatcher_handler app/
	cp target/release/netwatcher_main app/
	mv ebpf.o app/
	 

dev: 

	clang -g -target bpf -c src/backend/ebpf.c -o ebpf.o
	
	cargo build
	rm -fr app/
	mkdir -p app

	cp target/debug/netwatcher_handler app/
	cp target/debug/netwatcher_main app/

	mv ebpf.o app/

	 

run:
	sudo -v
	sudo mkdir -p /sys/fs/bpf/my_prog
	clang -g -target bpf -c src/backend/ebpf.c -o ebpf.o
	
	cargo build --release
	mkdir -p app
	cp target/release/netwatcher_handler app/
	cp target/release/netwatcher_main app/
	mv ebpf.o app/

	sudo bpftool prog loadall app/ebpf.o /sys/fs/bpf/my_prog pinmaps /sys/fs/bpf/my_prog autoattach
	sudo -E app/netwatcher_handler & app/netwatcher_main

run_dev:
	sudo -v
	sudo mkdir -p /sys/fs/bpf/my_prog
	clang -g -target bpf -c src/backend/ebpf.c -o ebpf.o
	
	cargo build 
	mkdir -p app
	cp target/debug/netwatcher_handler app/
	cp target/debug/netwatcher_main app/
	mv ebpf.o app/

	sudo bpftool prog loadall app/ebpf.o /sys/fs/bpf/my_prog pinmaps /sys/fs/bpf/my_prog autoattach
	sudo -E app/netwatcher_handler & app/netwatcher_main

clean:
	sudo -v
	-sudo pkill -f netwatcher_handler
	-sudo pkill netwatcher_main

	rm -fr app
	sudo rm -fr /sys/fs/bpf/my_prog
