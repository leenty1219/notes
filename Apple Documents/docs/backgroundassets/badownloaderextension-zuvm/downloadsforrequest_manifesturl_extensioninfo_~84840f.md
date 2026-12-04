---
title: "downloadsForRequest:manifestURL:extensionInfo:"
path: /documentation/backgroundassets/badownloaderextension-zuvm/downloadsforrequest:manifesturl:extensioninfo:
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-zuvm/downloadsforrequest:manifesturl:extensioninfo:
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# downloadsForRequest:manifestURL:extensionInfo:

*Instance Method*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```occ
- (NSSet<BADownload *> *) downloadsForRequest:(BAContentRequest) contentRequest manifestURL:(NSURL *) manifestURL extensionInfo:(BAAppExtensionInfo *) extensionInfo;
```

## See Also

### Checking for asset updates

- [`BAContentRequest`](../bacontentrequest.md) — A type that indicates the purpose of a content download request.
- [`BAAppExtensionInfo`](../baappextensioninfo.md)
