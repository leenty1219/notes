---
title: "AVAssetResourceRenewalRequest"
path: /documentation/avfoundation/avassetresourcerenewalrequest
url: https://developer.apple.com/documentation/avfoundation/avassetresourcerenewalrequest
kind: class
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetResourceRenewalRequest

*Class*

An object that encapsulates information about a resource request from a resource loader to renew a previously issued request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetResourceRenewalRequest
```

## Overview

When an [`AVURLAsset`](avurlasset.md) needs to renew a resource, because the [`renewalDate`](avassetresourceloadingcontentinformationrequest/renewaldate.md) has been set on a previous loading request, it asks its [`AVAssetResourceLoader`](avassetresourceloader.md) object to assist. The resource loader encapsulates the request information by creating an instance of this object, which it then hands to its delegate for processing. The delegate uses the information in this object to perform the request and report on the success or failure of the operation.

The `AVAssetResourceRenewalRequest` class is a subclass of [`AVAssetResourceLoadingRequest`](avassetresourceloadingrequest.md).

## Relationships

### Inherits From

- [`AVAssetResourceLoadingRequest`](avassetresourceloadingrequest.md) — An object that encapsulates information about a resource request from a resource loader object.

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
- [`AVAssetResourceLoadingRequestor`](avassetresourceloadingrequestor.md) — An object that contains information about the originator of a resource-loading request.
- [`AVAssetResourceLoadingDataRequest`](avassetresourceloadingdatarequest.md) — An object for requesting data from a resource that an asset resource-loading request references.
- [`AVAssetResourceLoadingContentInformationRequest`](avassetresourceloadingcontentinformationrequest.md) — A query for retrieving essential information about a resource that an asset resource-loading request references.
