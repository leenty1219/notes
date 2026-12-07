---
title: "BADownloadManagerDelegate"
path: /documentation/backgroundassets/badownloadmanagerdelegate
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanagerdelegate
kind: protocol
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# BADownloadManagerDelegate

*Protocol*

An interface for reacting to asset download events and processing concluded downloads.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
protocol BADownloadManagerDelegate : NSObjectProtocol
```

## Topics

### Reacting to download events

- [`downloadDidBegin(_:)`](badownloadmanagerdelegate/downloaddidbegin(__)~0962e3.md) — Informs the delegate about a started asset download.
- [`download(_:didReceive:completionHandler:)`](badownloadmanagerdelegate/download(__didreceive_completionhandler_)~73897c.md) — Tells the delegate to resolve the specified URL authentication challenge.
- [`download(_:didWriteBytes:totalBytesWritten:totalBytesExpectedToWrite:)`](badownloadmanagerdelegate/download(__didwritebytes_totalbyteswritten_totalbytesexpectedtowrite_)~ace1a4.md) — Informs the delegate about the progress of the specified asset download.
- [`downloadDidPause(_:)`](badownloadmanagerdelegate/downloaddidpause(__)~1d775b.md) — Informs the delegate about a paused asset download.

### Processing concluded downloads

- [`download(_:finishedWithFileURL:)`](badownloadmanagerdelegate/download(__finishedwithfileurl_)~baacea.md) — Informs the delegate about a finished asset download and provides the on-disk location.
- [`download(_:failedWithError:)`](badownloadmanagerdelegate/download(__failedwitherror_)~79288c.md) — Informs the delegate about a failed asset download.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Monitoring downloads

- [`delegate`](badownloadmanager/delegate.md) — The download manager’s delegate.
