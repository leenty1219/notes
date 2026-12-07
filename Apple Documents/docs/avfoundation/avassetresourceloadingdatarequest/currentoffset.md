---
title: "currentOffset"
path: /documentation/avfoundation/avassetresourceloadingdatarequest/currentoffset
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingdatarequest/currentoffset
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# currentOffset

*Instance Property*

The position within the resource of the next byte.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var currentOffset: Int64 { get }
```

## Discussion

When incrementally loading data you should begin loading at this offset, returning the data by invoking the [`respond(with:)`](respond(with_)~965b07.md) method. Bytes previous to this value have already been provided.

## See Also

### Providing data to a request

- [`respond(with:)`](respond(with_)~965b07.md) — Provides data to the loading request.
- [`requestedLength`](requestedlength.md) — The length, in bytes, of the data requested.
- [`requestedOffset`](requestedoffset.md) — The position within the resource of the first byte requested.
- [`requestsAllDataToEndOfResource`](requestsalldatatoendofresource.md) — A Boolean value that indicates the entire remaining length of the resource from the offest to the end of the resource is being requested.
