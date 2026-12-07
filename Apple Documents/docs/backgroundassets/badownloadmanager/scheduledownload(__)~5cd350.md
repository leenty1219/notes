---
title: "scheduleDownload(_:)"
path: /documentation/backgroundassets/badownloadmanager/scheduledownload(_:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanager/scheduledownload(_:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# scheduleDownload(_:)

*Instance Method*

Schedules an asset download to execute in the background at a nonspecific time in the future.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
func scheduleDownload(_ download: BADownload) throws
```

## Parameters

- `download`: The object that provides the URL of the asset to download.

## See Also

### Managing downloads

- [`startForegroundDownload(_:)`](startforegrounddownload(__)~7481a9.md) — Schedules an asset download that executes immediately in the foreground.
- [`cancel(_:)`](cancel(__)~b0fffa.md) — Cancels an asset download.
