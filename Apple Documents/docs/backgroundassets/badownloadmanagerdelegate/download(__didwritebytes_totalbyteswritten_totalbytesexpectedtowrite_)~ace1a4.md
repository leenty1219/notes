---
title: "download(_:didWriteBytes:totalBytesWritten:totalBytesExpectedToWrite:)"
path: /documentation/backgroundassets/badownloadmanagerdelegate/download(_:didwritebytes:totalbyteswritten:totalbytesexpectedtowrite:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanagerdelegate/download(_:didwritebytes:totalbyteswritten:totalbytesexpectedtowrite:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# download(_:didWriteBytes:totalBytesWritten:totalBytesExpectedToWrite:)

*Instance Method*

Informs the delegate about the progress of the specified asset download.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
optional func download(_ download: BADownload, didWriteBytes bytesWritten: Int64, totalBytesWritten: Int64, totalBytesExpectedToWrite totalExpectedBytes: Int64)
```

## Parameters

- `download`: The associated asset download.
- `bytesWritten`: The number of bytes the system writes to disk for the asset download since the previous execution of this method.
- `totalBytesWritten`: The total number of bytes the system writes to disk for the asset download.
- `totalExpectedBytes`: The total size, in bytes, that the framework expects to receive for the asset download.

## Discussion

Because the framework may be processing several asset downloads at once, it may call this method frequently and for different downloads. Cache an asset download’s [`uniqueIdentifier`](../badownload/uniqueidentifier.md) when you first schedule it, and then match the identifier against the same property on `download` so you can track the individual progress of all in-progress downloads.

## See Also

### Reacting to download events

- [`downloadDidBegin(_:)`](downloaddidbegin(__)~0962e3.md) — Informs the delegate about a started asset download.
- [`download(_:didReceive:completionHandler:)`](download(__didreceive_completionhandler_)~73897c.md) — Tells the delegate to resolve the specified URL authentication challenge.
- [`downloadDidPause(_:)`](downloaddidpause(__)~1d775b.md) — Informs the delegate about a paused asset download.
