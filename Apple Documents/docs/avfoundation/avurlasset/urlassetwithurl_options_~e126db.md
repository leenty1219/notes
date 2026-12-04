---
title: "URLAssetWithURL:options:"
path: /documentation/avfoundation/avurlasset/urlassetwithurl:options:
url: https://developer.apple.com/documentation/avfoundation/avurlasset/urlassetwithurl:options:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# URLAssetWithURL:options:

*Type Method*

Returns an asset that models the media resource found at the specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) URLAssetWithURL:(NSURL *) URL options:(NSDictionary<NSString *,id> *) options;
```

## Parameters

- `URL`: A URL that references the media for the asset to model.
- `options`: A dictionary that contains options used to customize the initialization of the asset.

  For possible keys and values, see [Initialization options](../initialization-options.md).

## Return Value

An asset that models the media resource found at `URL`.

## See Also

### Creating an asset

- [`init(url:options:)`](init(url_options_)-2x8uu~30ab5a.md) — Creates an asset that models the media resource at the specified URL.
- [Initialization options](../avurlasset-initialization-options.md) — Specify options to configure the initialization of a media asset.
