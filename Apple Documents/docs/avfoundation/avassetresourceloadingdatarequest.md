---
title: "AVAssetResourceLoadingDataRequest"
path: /documentation/avfoundation/avassetresourceloadingdatarequest
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingdatarequest
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetResourceLoadingDataRequest

*Class*

An object for requesting data from a resource that an asset resource-loading request references.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetResourceLoadingDataRequest
```

## Overview

The [`AVAssetResourceLoaderDelegate`](avassetresourceloaderdelegate.md) uses the `AVAssetResourceLoadingDataRequest` class to do the actual data reading, and its methods will be invoked, as necessary, to acquire data for the [`AVAssetResourceLoadingRequest`](avassetresourceloadingrequest.md) instance.

When the resource loading delegate, which implements the [`AVAssetResourceLoaderDelegate`](avassetresourceloaderdelegate.md) protocol, receives an instance of [`AVAssetResourceLoadingRequest`](avassetresourceloadingrequest.md) as the second parameter of the delegate’s [`resourceLoader(_:shouldWaitForLoadingOfRequestedResource:)`](avassetresourceloaderdelegate/resourceloader(__shouldwaitforloadingofrequestedresource_)~bd7cc9.md) method, it has the option of accepting responsibility for loading the referenced resource. If it accepts that responsibility, by returning [`true`](../swift/true.md), it must check whether the [`dataRequest`](avassetresourceloadingrequest/datarequest.md) property of the [`AVAssetResourceLoadingRequest`](avassetresourceloadingrequest.md) instance is not `nil`. If it is not `nil`, the resource loading delegate is informed of the range of bytes within the resource that are required by the underlying media system. In response, the data is provided by one or more invocations of [`respond(with:)`](avassetresourceloadingdatarequest/respond(with_)~965b07.md) as required to provide the requested data. The data can be provided in increments determined by the resource loading delegate according to convenience or efficiency.

When the [`AVAssetResourceLoadingRequest`](avassetresourceloadingrequest.md) method [`finishLoading()`](avassetresourceloadingrequest/finishloading().md) is invoked, the data request is considered fully satisfied. If the entire range of bytes requested has not yet been provided, the underlying media system assumes that the resource’s length is limited to the provided content.

## Topics

### Providing data to a request

- [`respond(with:)`](avassetresourceloadingdatarequest/respond(with_)~965b07.md) — Provides data to the loading request.
- [`requestedLength`](avassetresourceloadingdatarequest/requestedlength.md) — The length, in bytes, of the data requested.
- [`requestedOffset`](avassetresourceloadingdatarequest/requestedoffset.md) — The position within the resource of the first byte requested.
- [`currentOffset`](avassetresourceloadingdatarequest/currentoffset.md) — The position within the resource of the next byte.
- [`requestsAllDataToEndOfResource`](avassetresourceloadingdatarequest/requestsalldatatoendofresource.md) — A Boolean value that indicates the entire remaining length of the resource from the offest to the end of the resource is being requested.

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
- [`AVAssetResourceLoadingRequestor`](avassetresourceloadingrequestor.md) — An object that contains information about the originator of a resource-loading request.
- [`AVAssetResourceLoadingContentInformationRequest`](avassetresourceloadingcontentinformationrequest.md) — A query for retrieving essential information about a resource that an asset resource-loading request references.
