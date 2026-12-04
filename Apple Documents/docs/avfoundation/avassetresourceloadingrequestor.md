---
title: "AVAssetResourceLoadingRequestor"
path: /documentation/avfoundation/avassetresourceloadingrequestor
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequestor
kind: class
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+"
---

# AVAssetResourceLoadingRequestor

*Class*

An object that contains information about the originator of a resource-loading request.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+

```swift
class AVAssetResourceLoadingRequestor
```

## Topics

### Retrieving expired session reports

- [`providesExpiredSessionReports`](avassetresourceloadingrequestor/providesexpiredsessionreports.md) — A Boolean value that indicates whether the requestor provides expired session reports.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Resource loading

- [`AVAssetResourceLoader`](avassetresourceloader.md) — An object that mediates resource requests from a URL asset.
- [`AVAssetResourceLoaderDelegate`](avassetresourceloaderdelegate.md) — Methods you can implement to handle resource-loading requests coming from a URL asset.
- [`AVAssetResourceLoadingRequest`](avassetresourceloadingrequest.md) — An object that encapsulates information about a resource request from a resource loader object.
- [`AVAssetResourceRenewalRequest`](avassetresourcerenewalrequest.md) — An object that encapsulates information about a resource request from a resource loader to renew a previously issued request.
- [`AVAssetResourceLoadingDataRequest`](avassetresourceloadingdatarequest.md) — An object for requesting data from a resource that an asset resource-loading request references.
- [`AVAssetResourceLoadingContentInformationRequest`](avassetresourceloadingcontentinformationrequest.md) — A query for retrieving essential information about a resource that an asset resource-loading request references.
