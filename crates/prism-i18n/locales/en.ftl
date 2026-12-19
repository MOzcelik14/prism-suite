# Header & Navigation
suite-subtitle = Creative Desktop Application Suite
nav-apps = Applications
nav-whats-new = What's New

# App Catalog: triM.
app-trim-tagline = A lightweight, modern non-linear video editor
app-trim-description = Built in Rust with egui and system FFmpeg. Features high-performance multi-track timeline, color grading, and native exports.
app-trim-runtime-notes = Linux & Windows. Requires system FFmpeg and OpenGL 3.3+ GPU.

# App Catalog: steM.
app-stem-tagline = Non-destructive, real-time multi-track audio workstation
app-stem-description = High-performance audio workstation written in Rust. Zero-allocation real-time audio thread, spectral tools, multi-track mixing, and sample-accurate waveform editor.
app-stem-runtime-notes = Low-latency ALSA/PipeWire/JACK on Linux, WASAPI on Windows.

# App Catalog: beaM.
app-beam-tagline = Non-destructive RAW photo editor and library manager
app-beam-description = Modern, pure-Rust alternative to Adobe Lightroom built with wgpu and egui. Linear Rec.2020 working space with GPU-accelerated shader passes.
app-beam-runtime-notes = 64-bit multi-core CPU and modern GPU with Vulkan/DirectX 12/Metal support.
app-dram-tagline = Screenplay writing studio with Turkish & English formatting
app-dram-description = Focused desktop screenwriting app with industry-standard formatting, Courier Prime PDF export, scene navigator, and Fountain/FDX/Fade In support.
app-dram-runtime-notes = Standalone native binary; no external runtime dependencies required.

# App Catalog: jaM.
app-jam-tagline = Pattern-based music production studio and beatmaker
app-jam-description = Built on LoopCraft (MIT OR Apache-2.0) in Rust with wgpu and egui. Features a step sequencer, piano roll, playlist with audio stretching, mixer, drum pads, CLAP/VST3 plugins, and Turkish/English UI.
app-jam-runtime-notes = Linux, macOS & Windows. Native audio backend with low-latency playback and CLAP/VST3 support.

# Actions
action-launch = Launch
action-install = Install
action-update = Update
action-uninstall = Uninstall
action-rollback = Rollback
action-cancel-download = Cancel
action-settings = Settings
action-about = About
action-close = Close
action-refresh = Check for Updates
action-save = Save
action-cancel = Cancel
action-retry = Retry
action-details = Details
action-launch-running = Running
action-close-app = Close Application
action-update-now = Update Now
action-later = Later
action-view-notes = View Notes

# Status Badges
status-not-installed = Not Installed
status-no-release = In Development
action-source-repo = GitHub Repository
status-installed = Installed
status-update-available = Update Available
status-downloading = Downloading...
status-verifying = Verifying...
status-installing = Installing...
status-running = Running
status-error = Error
status-launcher-updating = Updating launcher...

# App Details Modal
details-title = Application Details
details-release-notes = Release Notes
details-runtime-notes = System Requirements & Runtime Notes
details-version = Version
details-published-at = Published
details-repository = Repository
details-branch = Default Branch
details-no-notes = No release notes published for this version.
details-rollback-desc = Revert to previously installed version

# What's New View
whats-new-title = Suite Release Highlights
whats-new-no-releases = No release notes available yet.

# Banner
banner-update-available = Update to prisM. Suite v{ $version } is available!

# Settings Dialog
settings-title = Settings
settings-language = Language
settings-language-en = English
settings-language-tr = Türkçe (Turkish)
settings-channel = Release Channel
settings-channel-stable = Stable
settings-channel-beta = Beta
settings-keep-versions = Keep Previous Versions
settings-install-directory = Installation Directory
settings-check-updates-launch = Check for updates on startup
settings-check-frequency = Check Frequency
settings-freq-launch = Every Launch
settings-freq-daily = Daily
settings-freq-weekly = Weekly
settings-freq-manual = Manual Only
settings-auto-update = Automatically download and apply updates
settings-browse = Browse...
settings-reset-defaults = Reset to Defaults

# Uninstall Dialog
uninstall-title = Uninstall Application
uninstall-confirm-msg = Are you sure you want to uninstall this application?
uninstall-remove-data = Remove user configuration and application data
uninstall-confirm-btn = Uninstall

# About Dialog
about-title = About prisM. Suite
about-tagline = Unified launcher and package manager for the creative suite
about-version = Version
about-license = License
about-source-code = Source Code
about-copyright = © Murat Özçelik. All rights reserved.

# Network & Operational Messages
error-rate-limit = GitHub API rate limit reached. Using cached releases if available.
error-offline = Network connection offline. Using local cached releases.
error-app-running = Application is currently running. Please close it first.
msg-installed-success = Application installed successfully.
msg-rollback-success = Successfully rolled back to previous version.
msg-uninstall-success = Application uninstalled successfully.
msg-launched-success = Application launched.
msg-launcher-updated = prisM. Suite has been updated to v{ $version }. Please restart.

# Toolbar & Grid
filter-all = All
filter-installed = Installed
filter-updates = Updates
section-creative-apps = Applications
apps-count-label = { $count } apps
btn-update-all = Update All
footer-checked = Last checked: Just now (GitHub)
footer-offline = Offline (Local)
status-available-to-install = Available
status-in-development = In Development
status-up-to-date = Up to Date

# Comparisons
compare-trim = Adobe Premiere Pro alternative
compare-stem = Audacity & Reaper alternative
compare-beam = Adobe Lightroom alternative
compare-dram = Final Draft & Fade In alternative
compare-jam = FL Studio & Ableton alternative

# Categories
category-trim = Video Editor
category-stem = Audio Workstation
category-beam = RAW Photo Editor
category-dram = Screenplay Editor
category-jam = Music Production

# Status & Badges
home-all-up-to-date = All apps are up to date
filter-no-results = No applications match this filter.
footer-open-source-note = Open-source, standalone native desktop tools.
footer-github-org = GitHub
version-current = Version { $version } · Up to date
version-installed = Version { $version } Installed
version-new-available = New Version: { $version }
status-error-msg = Error: { $message }
version-available-badge = v{ $version } Available
version-installed-badge = v{ $version } Installed
version-update-badge = v{ $version } Update
tooltip-open-github = Open { $app } GitHub repository
whats-new-subtitle = Recent release notes across suite applications
about-launcher-repo = GitHub Repository
about-org-repo = Developer Profile
settings-current-dir = Current: { $dir }
settings-section-general = General
settings-section-updates = Updates
settings-section-storage = Storage
about-arch = Architecture
about-graphics = Graphics
about-developer = Developer
about-ecosystem = Applications
sidebar-checking = Checking...
nav-recent-projects = Recent Projects
recent-subtitle = Quick access to projects opened across suite applications
recent-empty-title = No recent projects yet
recent-empty-desc = Projects opened via suite applications or `prism launch <app> <file>` will appear here.
recent-open = Open
recent-remove = Remove
recent-clear-all = Clear All
recent-missing-file = File not found on disk
recent-app-not-installed = { $app } is not installed yet
settings-disk-usage = Installed Apps Disk Usage
settings-clear-cache = Clear Cache
msg-cache-cleared = Cache cleared ({ $size } freed)
