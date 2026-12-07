---
title: "backgroundDownload(_:finishedWithFileURL:)"
path: /documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:finishedwithfileurl:)
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:finishedwithfileurl:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# backgroundDownload(_:finishedWithFileURL:)

*Instance Method*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
func backgroundDownload(_ finishedDownload: BADownload, finishedWithFileURL fileURL: URL)
```

## Default Implementations

### BADownloaderExtension Implementations

- [`backgroundDownload(_:finishedWithFileURL:)`](backgrounddownload(__finishedwithfileurl_)-4s70i~e88c97.md) — Handles a finished download
- [`backgroundDownload(_:finishedWithFileURL:)`](backgrounddownload(__finishedwithfileurl_)-5cjqw~fb204f.md) — This method is called when a download has finished but there is no `BADownloadManager` delegate to handle the completion event.

## See Also

### Processing downloads

- [`backgroundDownload(_:didReceive:)`](backgrounddownload(__didreceive_)~0f1bf0.md)
- [`backgroundDownload(_:failedWithError:)`](backgrounddownload(__failedwitherror_)~0e1c64.md)
