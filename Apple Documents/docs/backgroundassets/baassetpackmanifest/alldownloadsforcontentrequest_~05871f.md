---
title: "allDownloadsForContentRequest:"
path: /documentation/backgroundassets/baassetpackmanifest/alldownloadsforcontentrequest:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanifest/alldownloadsforcontentrequest:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# allDownloadsForContentRequest:

*Instance Method*

Creates download objects for every asset pack in this manifest.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (NSSet<BADownload *> *) allDownloadsForContentRequest:(BAContentRequest) contentRequest;
```

## Parameters

- `contentRequest`: The content request for the current extension invocation.

## Return Value

A collection of download objects.

## Discussion

The returned download objects can be scheduled with the download manager.

> **Remark**
>
> Use this method in your downloader extension; use [`allDownloads`](alldownloads.md) instead in your main application.

## See Also

### Accessing downloads

- [`allDownloads`](alldownloads.md) — Creates download objects for every asset pack in this manifest.
