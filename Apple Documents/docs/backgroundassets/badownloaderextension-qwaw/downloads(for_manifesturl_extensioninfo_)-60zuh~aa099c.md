---
title: "downloads(for:manifestURL:extensionInfo:)"
path: /documentation/backgroundassets/badownloaderextension-qwaw/downloads(for:manifesturl:extensioninfo:)-60zuh
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/downloads(for:manifesturl:extensioninfo:)-60zuh
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# downloads(for:manifestURL:extensionInfo:)

*Instance Method*

Returns asset-pack downloads to schedule.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func downloads(for request: BAContentRequest, manifestURL: URL, extensionInfo: BAAppExtensionInfo) -> Set<BADownload>
```

## Parameters

- `request`: The content request.
- `manifestURL`: A file URL to the manifest of asset packs that are available to download.
- `extensionInfo`: Information about the downloader extension.

## Return Value

The downloads to schedule.

## Discussion

> **Warning**
>
> Don’t override this default implementation.
