SHELL := /bin/bash
# toolchain/ holds only the flake files, so Nix does not copy the paper into its store.
ENV = nix develop 'path:./toolchain\#manuscript-pdf' --command
.PHONY: all manuscript check
all: check
manuscript:
	$(ENV) bash build.sh update
check:
	$(ENV) bash build.sh check
	bash verification/check.sh
