---
title: "backgroundDownload(_:failedWithError:)"
path: /documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:failedwitherror:)
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:failedwitherror:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# backgroundDownload(_:failedWithError:)

*Instance Method*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
func backgroundDownload(_ failedDownload: BADownload, failedWithError error: any Error)
```

## Default Implementations

### BADownloaderExtension Implementations

- [`backgroundDownload(_:failedWithError:)`](backgrounddownload(__failedwitherror_)-5geag~1ec59f.md) — Handles a failed download.
- [`backgroundDownload(_:failedWithError:)`](backgrounddownload(__failedwitherror_)-9erie~2cac46.md) — This method is called when a download has failed but there is no `BADownloadManager` delegate to handle the completion event. When a download has failed, this method will be invoked. If a download fails you may reschedule it with `BADown...

## See Also

### Processing downloads

- [`backgroundDownload(_:didReceive:)`](backgrounddownload(__didreceive_)~0f1bf0.md)
- [`backgroundDownload(_:finishedWithFileURL:)`](backgrounddownload(__finishedwithfileurl_)~000089.md)
