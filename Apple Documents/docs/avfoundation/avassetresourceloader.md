---
title: "AVAssetResourceLoader"
path: /documentation/avfoundation/avassetresourceloader
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloader
kind: class
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetResourceLoader

*Class*

An object that mediates resource requests from a URL asset.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetResourceLoader
```

## Overview

You do not create resource loader objects yourself. Instead, you retrieve a resource loader from the [`resourceLoader`](avurlasset/resourceloader.md) property of an [`AVURLAsset`](avurlasset.md) object and use it to assign your custom delegate object.

The delegate you associate with this object must adopt the [`AVAssetResourceLoaderDelegate`](avassetresourceloaderdelegate.md) protocol. For more information, see [`AVAssetResourceLoaderDelegate`](avassetresourceloaderdelegate.md).

## Topics

### Accessing the delegate

- [`setDelegate(_:queue:)`](avassetresourceloader/setdelegate(__queue_)~ff6015.md) — Sets the delegate and dispatch queue to use with the resource loader.
- [`delegate`](avassetresourceloader/delegate.md) — The delegate object to use when handling resource requests.
- [`AVAssetResourceLoaderDelegate`](avassetresourceloaderdelegate.md) — Methods you can implement to handle resource-loading requests coming from a URL asset.
- [`delegateQueue`](avassetresourceloader/delegatequeue.md) — The dispatch queue to use when handling resource requests.

### Loading content keys

- [`preloadsEligibleContentKeys`](avassetresourceloader/preloadseligiblecontentkeys.md) — A Boolean value that indicates whether content keys will be loaded as quickly as possible.

### Supporting Common Media Client Data

- [`sendsCommonMediaClientDataAsHTTPHeaders`](avassetresourceloader/sendscommonmediaclientdataashttpheaders.md) — A Boolean value that indicates whether to enable attaching Common Media Client Data as HTTP request headers.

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

- [`AVAssetResourceLoaderDelegate`](avassetresourceloaderdelegate.md) — Methods you can implement to handle resource-loading requests coming from a URL asset.
- [`AVAssetResourceLoadingRequest`](avassetresourceloadingrequest.md) — An object that encapsulates information about a resource request from a resource loader object.
- [`AVAssetResourceRenewalRequest`](avassetresourcerenewalrequest.md) — An object that encapsulates information about a resource request from a resource loader to renew a previously issued request.
- [`AVAssetResourceLoadingRequestor`](avassetresourceloadingrequestor.md) — An object that contains information about the originator of a resource-loading request.
- [`AVAssetResourceLoadingDataRequest`](avassetresourceloadingdatarequest.md) — An object for requesting data from a resource that an asset resource-loading request references.
- [`AVAssetResourceLoadingContentInformationRequest`](avassetresourceloadingcontentinformationrequest.md) — A query for retrieving essential information about a resource that an asset resource-loading request references.
