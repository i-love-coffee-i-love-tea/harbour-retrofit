Name:       harbour-retrofit
Summary:    RetroFIT — Garmin FIT file manager
Version:    0.1.0
Release:    126
Group:      Utilities
License:    MIT
URL:        https://github.com/gobuki/retrofit
Source0:    %{name}-%{version}.tar.bz2
Requires:   sailfishsilica-qt5 >= 0.10.9
BuildRequires:  pkgconfig(sailfishapp) >= 1.0.2
BuildRequires:  pkgconfig(Qt5Core)
BuildRequires:  pkgconfig(Qt5Qml)
BuildRequires:  pkgconfig(Qt5Quick)
BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  rust-std-static
BuildRequires:  gcc-c++
BuildRequires:  meego-rpm-config

%description
RetroFIT is a Garmin FIT file manager for Sailfish OS.
It allows you to manage locations and courses on your Garmin watch.

%prep
%setup -q -n %{name}-%{version}

%build

# qmake setup (following Whisperfish's approach)
# qttypes tries qmake6 first, so point it straight to qmake
export QMAKE=/usr/bin/qmake

# Cross-compilation setup (following Whisperfish's approach)
%ifarch aarch64
export SB2_RUST_TARGET_TRIPLE=aarch64-unknown-linux-gnu
export CFLAGS_aarch64_unknown_linux_gnu=$CFLAGS
export CXXFLAGS_aarch64_unknown_linux_gnu=$CXXFLAGS
%endif

rustc --version
cargo --version

cargo build --release -p harbour-retrofit

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}%{_bindir}

# Find the binary — cargo puts it in target/<triple>/release/ when cross-compiling
BINARY=$(find target -name harbour-retrofit -type f -path "*/release/harbour-retrofit" | head -1)
if [ -z "$BINARY" ]; then
  echo "ERROR: harbour-retrofit binary not found in target/"
  find target -name harbour-retrofit -type f
  exit 1
fi
install -m 755 "$BINARY" %{buildroot}%{_bindir}/%{name}

mkdir -p %{buildroot}%{_datadir}/%{name}/qml
cp -r retrofit-sailfish/qml/* %{buildroot}%{_datadir}/%{name}/qml/

mkdir -p %{buildroot}%{_datadir}/applications
cat > %{buildroot}%{_datadir}/applications/%{name}.desktop << EOF
[Desktop Entry]
Type=Application
X-Nemo-Application-Type=silica-qt5
Icon=%{name}
Exec=%{name}
Name=RetroFIT

[X-Sailjail]
Permissions=Internet RemovableMedia UserDirs
DBusSystemTalk=org.freedesktop.UDisks2
PrivateBin=harbour-retrofit
OrganizationName=org.gobuki
ApplicationName=harbour-retrofit
EOF

mkdir -p %{buildroot}%{_datadir}/mapplauncherd/privileges.d
install -m 644 %{_sourcedir}/%{name}.privileges %{buildroot}%{_datadir}/mapplauncherd/privileges.d/

mkdir -p %{buildroot}%{_sysconfdir}/sailjail/permissions
install -m 644 %{_sourcedir}/%{name}.profile %{buildroot}%{_sysconfdir}/sailjail/permissions/

mkdir -p %{buildroot}%{_datadir}/icons/hicolor/86x86/apps
# TODO: install app icon

%files
%defattr(-,root,root,-)
%{_bindir}/%{name}
%{_datadir}/%{name}/qml
%{_datadir}/applications/%{name}.desktop
%{_datadir}/mapplauncherd/privileges.d/%{name}.privileges
%config %{_sysconfdir}/sailjail/permissions/%{name}.profile
