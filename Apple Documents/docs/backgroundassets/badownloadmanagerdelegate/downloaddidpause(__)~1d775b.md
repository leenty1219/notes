---
title: "downloadDidPause(_:)"
path: /documentation/backgroundassets/badownloadmanagerdelegate/downloaddidpause(_:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanagerdelegate/downloaddidpause(_:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# downloadDidPause(_:)

*Instance Method*

Informs the delegate about a paused asset download.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
optional func downloadDidPause(_ download: BADownload)
```

## Parameters

- `download`: The paused asset download.

## See Also

### Reacting to download events

- [`downloadDidBegin(_:)`](downloaddidbegin(__)~0962e3.md) — Informs the delegate about a started asset download.
- [`download(_:didReceive:completionHandler:)`](download(__didreceive_completionhandler_)~73897c.md) — Tells the delegate to resolve the specified URL authentication challenge.
- [`download(_:didWriteBytes:totalBytesWritten:totalBytesExpectedToWrite:)`](download(__didwritebytes_totalbyteswritten_totalbytesexpectedtowrite_)~ace1a4.md) — Informs the delegate about the progress of the specified asset download.
