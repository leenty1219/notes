---
title: "contentLength"
path: /documentation/avfoundation/avassetresourceloadingcontentinformationrequest/contentlength
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingcontentinformationrequest/contentlength
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# contentLength

*Instance Property*

The length, in bytes, of the requested resource.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var contentLength: Int64 { get set }
```

## Discussion

Before finishing loading an [`AVAssetResourceLoadingRequest`](../avassetresourceloadingrequest.md) instance, if its [`contentInformationRequest`](../avassetresourceloadingrequest/contentinformationrequest.md) property is not `nil`, set the value of the `contentLength` property to the number of bytes contained by the requested resource.

## See Also

### Configuring content information

- [`allowedContentTypes`](allowedcontenttypes.md) — The types of data that are accepted as a valid response for the requested resource.
- [`contentType`](contenttype.md) — The UTI that specifies the type of data contained by the requested resource.
- [`isByteRangeAccessSupported`](isbyterangeaccesssupported.md) — A Boolean value that indicates whether random access to arbitrary ranges of bytes of the resource is supported.
- [`renewalDate`](renewaldate.md) — The date at which a new resource loading request will be issued for resources that expire, if the media system still requires it.
- [`isEntireLengthAvailableOnDemand`](isentirelengthavailableondemand.md) — A Boolean value that indicates whether asset data loading can expect data immediately.
