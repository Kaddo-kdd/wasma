Name:           wasma
Version:        %{_wasma_version}
Release:        1
Summary:        Wasma CLI — WebAssembly agent-native runtime and toolchain
License:        MIT
URL:            https://wasma.org
BuildArch:      x86_64
Requires:       glibc >= 2.31

%description
Wasma is an agent-native WebAssembly runtime and toolchain for compiling,
verifying, testing, running and publishing verifiable WASM components.

%install
mkdir -p %{buildroot}/usr/bin
mkdir -p %{buildroot}/usr/share/doc/wasma
install -m 0755 %{_wasma_staging}/wasma %{buildroot}/usr/bin/wasma
install -m 0644 %{_wasma_staging}/LICENSE %{buildroot}/usr/share/doc/wasma/LICENSE
install -m 0644 %{_wasma_staging}/README.md %{buildroot}/usr/share/doc/wasma/README.md

%files
%attr(0755, root, root) /usr/bin/wasma
%doc /usr/share/doc/wasma/LICENSE
%doc /usr/share/doc/wasma/README.md
