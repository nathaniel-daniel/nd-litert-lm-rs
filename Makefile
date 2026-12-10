OXFMT = pnpx oxfmt

.PHONY: fmt
fmt:
	$(OXFMT) README.md .github deny.toml **/Cargo.toml
