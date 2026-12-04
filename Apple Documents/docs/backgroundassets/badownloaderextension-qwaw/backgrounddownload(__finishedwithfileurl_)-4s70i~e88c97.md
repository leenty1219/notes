---
title: "backgroundDownload(_:finishedWithFileURL:)"
path: /documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:finishedwithfileurl:)-4s70i
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:finishedwithfileurl:)-4s70i
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# backgroundDownload(_:finishedWithFileURL:)

*Instance Method*

Handles a finished download

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func backgroundDownload(_ finishedDownload: BADownload, finishedWithFileURL fileURL: URL)
```

## Parameters

- `finishedDownload`: The finished download.
- `fileURL`: The file URL at which the downloaded asset pack was saved.

## Discussion

> **Warning**
>
> Don’t override this default implementation.
