---
title: "assetReaderWithAsset:error:"
path: /documentation/avfoundation/avassetreader/assetreaderwithasset:error:
url: https://developer.apple.com/documentation/avfoundation/avassetreader/assetreaderwithasset:error:
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# assetReaderWithAsset:error:

*Type Method*

Returns a new object to read media data from an asset.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) assetReaderWithAsset:(AVAsset *) asset error:(NSError **) outError;
```

## Parameters

- `asset`: The asset from which to read media data.
- `outError`: On return, if the initialization fails, a pointer to an error object provides the details of the failure.

## Return Value

A new asset reader object.

## See Also

### Creating an asset reader

- [`init(asset:)`](init(asset_)~31277b.md) — Creates an object to read media data from an asset.
