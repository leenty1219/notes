---
title: "backgroundDownload(_:failedWithError:)"
path: /documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:failedwitherror:)-5geag
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:failedwitherror:)-5geag
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# backgroundDownload(_:failedWithError:)

*Instance Method*

Handles a failed download.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func backgroundDownload(_ failedDownload: BADownload, failedWithError error: any Error)
```

## Parameters

- `failedDownload`: The failed download.
- `error`: The error.

## Discussion

> **Warning**
>
> Don’t override this default implementation.
