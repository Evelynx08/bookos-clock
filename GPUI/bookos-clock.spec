%global debug_package %{nil}
Name:           bookos-clock
Version:        0.6.2
Release:        1%{?dist}
Summary:        Reloj nativo de BookOS con GPUI
License:        LicenseRef-BookOS
Requires:       vulkan-loader
Requires:       libnotify
Requires:       pulseaudio-utils
Requires:       sound-theme-freedesktop

%description
Reloj mundial, alarmas, cronómetro y cuenta atrás de BookOS.

%install
install -Dm755 %{raiz}/target/release/bookos-clock %{buildroot}%{_bindir}/bookos-clock
install -Dm644 %{raiz}/data/bookos-clock.desktop %{buildroot}%{_datadir}/applications/bookos-clock.desktop
install -Dm644 %{raiz}/data/bookos-clock.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/bookos-clock.svg
install -Dm644 %{raiz}/data/bookos-clock.png %{buildroot}%{_datadir}/icons/hicolor/512x512/apps/bookos-clock.png
install -Dm644 %{raiz}/data/bookos-clock.service %{buildroot}%{_userunitdir}/bookos-clock.service
install -Dm644 %{raiz}/data/bookos-clock-autostart.desktop %{buildroot}%{_sysconfdir}/xdg/autostart/bookos-clock.desktop

%files
%{_bindir}/bookos-clock
%{_datadir}/applications/bookos-clock.desktop
%{_datadir}/icons/hicolor/scalable/apps/bookos-clock.svg
%{_datadir}/icons/hicolor/512x512/apps/bookos-clock.png
%{_userunitdir}/bookos-clock.service
%config(noreplace) %{_sysconfdir}/xdg/autostart/bookos-clock.desktop
