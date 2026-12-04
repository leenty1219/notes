---
title: "requestedOffset"
path: /documentation/avfoundation/avassetresourceloadingdatarequest/requestedoffset
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingdatarequest/requestedoffset
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# requestedOffset

*Instance Property*

The position within the resource of the first byte requested.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var requestedOffset: Int64 { get }
```

## Discussion

When all of the requested bytes that can be provided have been loaded—including the possible [`contentInformationRequest`](../avassetresourceloadingrequest/contentinformationrequest.md) data in the [`AVAssetResourceLoadingRequest`](../avassetresourceloadingrequest.md) instance that contains the receiver—the delegate should respond by invoking [`finishLoading()`](../avassetresourceloadingrequest/finishloading().md).

If the `requestedOffset` value is beyond the content length of the resource, the [`AVAssetResourceLoadingRequest`](../avassetresourceloadingrequest.md) instance is sent a [`finishLoading()`](../avassetresourceloadingrequest/finishloading().md) message without any prior invocations of [`respond(with:)`](respond(with_)~965b07.md).

## See Also

### Providing data to a request

- [`respond(with:)`](respond(with_)~965b07.md) — Provides data to the loading request.
- [`requestedLength`](requestedlength.md) — The length, in bytes, of the data requested.
- [`currentOffset`](currentoffset.md) — The position within the resource of the next byte.
- [`requestsAllDataToEndOfResource`](requestsalldatatoendofresource.md) — A Boolean value that indicates the entire remaining length of the resource from the offest to the end of the resource is being requested.
