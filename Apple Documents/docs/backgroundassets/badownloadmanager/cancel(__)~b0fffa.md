---
title: "cancel(_:)"
path: /documentation/backgroundassets/badownloadmanager/cancel(_:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanager/cancel(_:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# cancel(_:)

*Instance Method*

Cancels an asset download.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
func cancel(_ download: BADownload) throws
```

## Parameters

- `download`: The object that identifies the scheduled or in-progress download to cancel.

## See Also

### Managing downloads

- [`scheduleDownload(_:)`](scheduledownload(__)~5cd350.md) — Schedules an asset download to execute in the background at a nonspecific time in the future.
- [`startForegroundDownload(_:)`](startforegrounddownload(__)~7481a9.md) — Schedules an asset download that executes immediately in the foreground.
