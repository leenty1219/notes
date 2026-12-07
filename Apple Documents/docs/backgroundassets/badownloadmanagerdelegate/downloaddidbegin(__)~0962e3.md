---
title: "downloadDidBegin(_:)"
path: /documentation/backgroundassets/badownloadmanagerdelegate/downloaddidbegin(_:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanagerdelegate/downloaddidbegin(_:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# downloadDidBegin(_:)

*Instance Method*

Informs the delegate about a started asset download.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
optional func downloadDidBegin(_ download: BADownload)
```

## Parameters

- `download`: The started asset download.

## See Also

### Reacting to download events

- [`download(_:didReceive:completionHandler:)`](download(__didreceive_completionhandler_)~73897c.md) — Tells the delegate to resolve the specified URL authentication challenge.
- [`download(_:didWriteBytes:totalBytesWritten:totalBytesExpectedToWrite:)`](download(__didwritebytes_totalbyteswritten_totalbytesexpectedtowrite_)~ace1a4.md) — Informs the delegate about the progress of the specified asset download.
- [`downloadDidPause(_:)`](downloaddidpause(__)~1d775b.md) — Informs the delegate about a paused asset download.
