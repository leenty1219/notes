---
title: "downloads(for:manifestURL:extensionInfo:)"
path: /documentation/backgroundassets/badownloaderextension-qwaw/downloads(for:manifesturl:extensioninfo:)
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/downloads(for:manifesturl:extensioninfo:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# downloads(for:manifestURL:extensionInfo:)

*Instance Method*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
func downloads(for request: BAContentRequest, manifestURL: URL, extensionInfo: BAAppExtensionInfo) -> Set<BADownload>
```

## Default Implementations

### BADownloaderExtension Implementations

- [`downloads(for:manifestURL:extensionInfo:)`](downloads(for_manifesturl_extensioninfo_)-60zuh~aa099c.md) — Returns asset-pack downloads to schedule.
- [`downloads(for:manifestURL:extensionInfo:)`](downloads(for_manifesturl_extensioninfo_)-7zv3a~197644.md) — Invoked by the system when the extension should check for updated content. This method will be invoked by the system upon requested events defined in `BAContentRequest`. This method should return a set of all `BAURLDownload`’s that your ...

## See Also

### Checking for asset updates

- [`BAContentRequest`](../bacontentrequest.md) — A type that indicates the purpose of a content download request.
- [`BAAppExtensionInfo`](../baappextensioninfo.md)
