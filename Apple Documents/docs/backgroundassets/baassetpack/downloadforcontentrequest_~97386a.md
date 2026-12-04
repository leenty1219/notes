---
title: "downloadForContentRequest:"
path: /documentation/backgroundassets/baassetpack/downloadforcontentrequest:
url: https://developer.apple.com/documentation/backgroundassets/baassetpack/downloadforcontentrequest:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# downloadForContentRequest:

*Instance Method*

Creates a download object for the asset pack that you schedule using a download manager.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (BADownload *) downloadForContentRequest:(BAContentRequest) contentRequest;
```

## Parameters

- `contentRequest`: The content request for the current extension invocation.

## Return Value

A download object.

## Discussion

> **Remark**
>
> Use this method in your downloader extension; use [`download`](download.md) instead in your main app.

## See Also

### Downloading assets

- [`download`](download.md) — Creates a download object for the asset pack that you schedule using a download manager.
- [`downloadSize`](downloadsize.md) — The size of the download file containing the asset pack in bytes.
