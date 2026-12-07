---
title: "download(_:failedWithError:)"
path: /documentation/backgroundassets/badownloadmanagerdelegate/download(_:failedwitherror:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanagerdelegate/download(_:failedwitherror:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# download(_:failedWithError:)

*Instance Method*

Informs the delegate about a failed asset download.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
optional func download(_ download: BADownload, failedWithError error: any Error)
```

## Parameters

- `download`: The failed asset download.
- `error`: An object that provides detailed information about why the framework isn’t able to download the asset.

## See Also

### Processing concluded downloads

- [`download(_:finishedWithFileURL:)`](download(__finishedwithfileurl_)~baacea.md) — Informs the delegate about a finished asset download and provides the on-disk location.
