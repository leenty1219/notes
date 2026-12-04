---
title: "renewalDate"
path: /documentation/avfoundation/avassetresourceloadingcontentinformationrequest/renewaldate
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingcontentinformationrequest/renewaldate
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# renewalDate

*Instance Property*

The date at which a new resource loading request will be issued for resources that expire, if the media system still requires it.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var renewalDate: Date? { get set }
```

## Discussion

If the asset resource is prone to expiry set the value of this property to the date at which a renewal should be triggered. You must do this before you finish loading an [`AVAssetResourceLoadingRequest`](../avassetresourceloadingrequest.md) object. This value must be set sufficiently early enough to allow an `AVAssetResourceRenewalRequest`, delivered to the delegate’s `resourceLoader:shouldWaitForRenewalOfRequestedResource:` method ß to finish before the actual expiry time, otherwise media playback may fail.

## See Also

### Configuring content information

- [`allowedContentTypes`](allowedcontenttypes.md) — The types of data that are accepted as a valid response for the requested resource.
- [`contentType`](contenttype.md) — The UTI that specifies the type of data contained by the requested resource.
- [`contentLength`](contentlength.md) — The length, in bytes, of the requested resource.
- [`isByteRangeAccessSupported`](isbyterangeaccesssupported.md) — A Boolean value that indicates whether random access to arbitrary ranges of bytes of the resource is supported.
- [`isEntireLengthAvailableOnDemand`](isentirelengthavailableondemand.md) — A Boolean value that indicates whether asset data loading can expect data immediately.
