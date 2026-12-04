---
title: "startForegroundDownload(_:)"
path: /documentation/backgroundassets/badownloadmanager/startforegrounddownload(_:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanager/startforegrounddownload(_:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# startForegroundDownload(_:)

*Instance Method*

Schedules an asset download that executes immediately in the foreground.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
func startForegroundDownload(_ download: BADownload) throws
```

## Parameters

- `download`: The object that provides the URL of the asset to download.

## Discussion

Use this method to start new asset downloads immediately, or to promote existing, queued downloads that are yet to start. Only use this method in your app; the framework throws an error if you attempt to start a foreground download in your extension.

## See Also

### Managing downloads

- [`scheduleDownload(_:)`](scheduledownload(__)~5cd350.md) — Schedules an asset download to execute in the background at a nonspecific time in the future.
- [`cancel(_:)`](cancel(__)~b0fffa.md) — Cancels an asset download.
