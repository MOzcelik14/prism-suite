# Header & Navigation
suite-subtitle = Yaratıcı Masaüstü Uygulama Paketi
nav-apps = Uygulamalar
nav-whats-new = Yenilikler

# App Catalog: triM.
app-trim-tagline = Hafif, modern ve doğrusal olmayan video düzenleyici
app-trim-description = Rust ve egui ile geliştirilmiş, sistem FFmpeg destekli yüksek performanslı zaman çizelgesi, renk derecelendirme ve dışa aktarma iş akışı.
app-trim-runtime-notes = Linux & Windows. Sistem FFmpeg ve OpenGL 3.3+ destekli grafik kartı önerilir.

# App Catalog: steM.
app-stem-tagline = Tahribatsız ve gerçek zamanlı çok kanallı ses çalışma istasyonu
app-stem-description = Rust ile geliştirilmiş yüksek performanslı ses iş istasyonu. Kilit ve tahsis içermeyen ses iş parçacığı, spektral araçlar, miksaj ve hassas dalga formu düzenleyici.
app-stem-runtime-notes = Düşük gecikmeli ALSA/PipeWire/JACK (Linux) veya WASAPI (Windows).

# App Catalog: beaM.
app-beam-tagline = Tahribatsız RAW fotoğraf düzenleyici ve kütüphane yöneticisi
app-beam-description = wgpu ve egui ile geliştirilmiş modern, saf Rust Adobe Lightroom alternatifi. Lineer Rec.2020 renk uzayında GPU hızlandırmalı gölgelendirici geçişleri.
app-beam-runtime-notes = 64-bit çok çekirdekli işlemci ve Vulkan/DirectX 12/Metal uyumlu modern grafik işlemci önerilir.
app-dram-tagline = Türkçe ve İngilizce senaryo kurallarına tam uyumlu senaryo editörü
app-dram-description = Otomatik senaryo biçimlendirme, Courier Prime gömülü PDF çıktısı, sahne gezgini ve Fountain/FDX/Fade In uyumu sunan odaklanmış senaryo yazım uygulaması.
app-dram-runtime-notes = Bağımsız yerel uygulama; harici çalışma zamanı gerektirmez.

# App Catalog: jaM.
app-jam-tagline = Pattern tabanlı müzik prodüksiyon stüdyosu ve beatmaker
app-jam-description = LoopCraft (MIT OR Apache-2.0) temel alınarak Rust, wgpu ve egui ile geliştirildi. Step sequencer, piano roll, ses esnetmeli playlist, mikser, drum pad, CLAP/VST3 eklenti ve Türkçe/İngilizce arayüz desteği sunar.
app-jam-runtime-notes = Linux, macOS ve Windows. Düşük gecikmeli yerel ses çıkışı ve CLAP/VST3 eklenti desteği.

# Actions
action-launch = Başlat
action-install = Yükle
action-update = Güncelle
action-uninstall = Kaldır
action-rollback = Geri Al
action-cancel-download = İptal Et
action-settings = Ayarlar
action-about = Hakkında
action-close = Kapat
action-refresh = Güncellemeleri Denetle
action-save = Kaydet
action-cancel = İptal
action-retry = Yeniden Dene
action-details = Ayrıntılar
action-launch-running = Çalışıyor
action-close-app = Uygulamayı Kapat
action-update-now = Şimdi Güncelle
action-later = Daha Sonra
action-view-notes = Notları Gör

# Status Badges
status-not-installed = Yüklü Değil
status-no-release = Geliştirme Aşamasında
action-source-repo = GitHub Deposu
status-installed = Yüklü
status-update-available = Güncelleme Mevcut
status-downloading = İndiriliyor...
status-verifying = Doğrulanıyor...
status-installing = Kuruluyor...
status-running = Çalışıyor
status-error = Hata
status-launcher-updating = Başlatıcı güncelleniyor...

# App Details Modal
details-title = Uygulama Ayrıntıları
details-release-notes = Sürüm Notları
details-runtime-notes = Sistem Gereksinimleri ve Çalışma Notları
details-version = Sürüm
details-published-at = Yayınlanma Tarihi
details-repository = Kaynak Deposu
details-branch = Varsayılan Dal
details-no-notes = Bu sürüm için sürüm notu girilmemiş.
details-rollback-desc = Önceden kurulu olan sürüme geri dön

# What's New View
whats-new-title = Sürüm Yenilikleri ve Notlar
whats-new-no-releases = Henüz sürüm notu bulunmuyor.

# Banner
banner-update-available = prisM. Suite v{ $version } güncellemesi mevcut!

# Settings Dialog
settings-title = Ayarlar
settings-language = Dil
settings-language-en = English (İngilizce)
settings-language-tr = Türkçe
settings-channel = Güncelleme Kanalı
settings-channel-stable = Kararlı (Stable)
settings-channel-beta = Beta
settings-keep-versions = Önceki Sürümleri Sakla
settings-install-directory = Kurulum Dizini
settings-check-updates-launch = Başlangıçta güncellemeleri denetle
settings-check-frequency = Güncelleme Denetleme Sıklığı
settings-freq-launch = Her Başlangıçta
settings-freq-daily = Günlük
settings-freq-weekly = Haftalık
settings-freq-manual = Yalnızca Manuel
settings-auto-update = Güncellemeleri otomatik indir ve uygula
settings-browse = Gözat...
settings-reset-defaults = Varsayılanlara Sıfırla

# Uninstall Dialog
uninstall-title = Uygulamayı Kaldır
uninstall-confirm-msg = Bu uygulamayı sisteminizden kaldırmak istediğinizden emin misiniz?
uninstall-remove-data = Kullanıcı yapılandırmasını ve uygulama verilerini de sil
uninstall-confirm-btn = Kaldır

# About Dialog
about-title = prisM. Suite Hakkında
about-tagline = Yaratıcı uygulama paketi için birleşik başlatıcı ve paket yöneticisi
about-version = Sürüm
about-license = Lisans
about-source-code = Kaynak Kodu
about-copyright = © Murat Özçelik. Tüm hakları saklıdır.

# Network & Operational Messages
error-rate-limit = GitHub API istek sınırına ulaşıldı. Varsa önbellekteki sürümler kullanılıyor.
error-offline = Ağ bağlantısı çevrimdışı. Varsa yerel önbellek kullanılıyor.
error-app-running = Uygulama şu anda çalışıyor. Lütfen önce uygulamayı kapatın.
msg-installed-success = Uygulama başarıyla kuruldu.
msg-rollback-success = Önceki sürüme başarıyla geri dönüldü.
msg-uninstall-success = Uygulama başarıyla kaldırıldı.
msg-launched-success = Uygulama başlatıldı.
msg-launcher-updated = prisM. Suite v{ $version } sürümüne güncellendi. Lütfen yeniden başlatın.

# Toolbar & Grid
filter-all = Tümü
filter-installed = Yüklü
filter-updates = Güncellemeler
section-creative-apps = Uygulamalar
apps-count-label = { $count } uygulama
btn-update-all = Tümünü Güncelle
footer-checked = Son denetim: Az önce (GitHub)
footer-offline = Çevrimdışı (Yerel)
status-available-to-install = Kurulabilir
status-in-development = Geliştiriliyor
status-up-to-date = Güncel

# Comparisons
compare-trim = Adobe Premiere Pro alternatifi
compare-stem = Audacity ve Reaper alternatifi
compare-beam = Adobe Lightroom alternatifi
compare-dram = Final Draft ve Fade In alternatifi
compare-jam = FL Studio ve Ableton alternatifi

# Categories
category-trim = Video Düzenleyici
category-stem = Ses İstasyonu
category-beam = RAW Fotoğraf Düzenleyici
category-dram = Senaryo Editörü
category-jam = Müzik Prodüksiyon

# Status & Badges
home-all-up-to-date = Tüm uygulamalar güncel
filter-no-results = Bu filtreye uygun uygulama yok.
footer-open-source-note = Açık kaynaklı, bağımsız masaüstü araçları.
footer-github-org = GitHub
version-current = Sürüm { $version } · Güncel
version-installed = Sürüm { $version } Kurulu
version-new-available = Yeni Sürüm: { $version }
status-error-msg = Hata: { $message }
version-available-badge = v{ $version } Mevcut
version-installed-badge = v{ $version } Kurulu
version-update-badge = v{ $version } Güncelleme
tooltip-open-github = { $app } GitHub deposunu aç
whats-new-subtitle = Paket uygulamalarındaki son sürüm notları
about-launcher-repo = GitHub Deposu
about-org-repo = Geliştirici Profili
settings-current-dir = Mevcut: { $dir }
settings-section-general = Genel
settings-section-updates = Güncellemeler
settings-section-storage = Depolama
about-arch = Mimari
about-graphics = Grafik Motoru
about-developer = Geliştirici
about-ecosystem = Uygulamalar
sidebar-checking = Denetleniyor...
nav-recent-projects = Son Projeler
recent-subtitle = Paket uygulamalarında açılan projelere hızlı erişim
recent-empty-title = Henüz son proje yok
recent-empty-desc = Uygulamalardan veya `prism launch <uygulama> <dosya>` komutuyla açılan projeler burada listelenir.
recent-open = Aç
recent-remove = Kaldır
recent-clear-all = Tümünü Temizle
recent-missing-file = Dosya diskte bulunamadı
recent-app-not-installed = { $app } henüz kurulu değil
settings-disk-usage = Kurulu Uygulama Disk Kullanımı
settings-clear-cache = Önbelleği Temizle
msg-cache-cleared = Önbellek temizlendi ({ $size } açıldı)
