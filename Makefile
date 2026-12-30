SHELL := /bin/bash
ENV = nix develop 'path:.\#manuscript-pdf' --command
.PHONY: all manuscript check
all: check
manuscript:
	$(ENV) bash build.sh update
check:
	$(ENV) bash build.sh check
	bash verification/check.sh
