---
title: "AVAssetResourceLoadingRequest"
path: /documentation/avfoundation/avassetresourceloadingrequest
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest
kind: class
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetResourceLoadingRequest

*Class*

An object that encapsulates information about a resource request from a resource loader object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetResourceLoadingRequest
```

## Overview

When an [`AVURLAsset`](avurlasset.md) object needs help loading a resource, it asks its [`AVAssetResourceLoader`](avassetresourceloader.md) object to assist. The resource loader encapsulates the request information by creating an instance of this object, which it then hands to its delegate object for processing. The delegate uses the information in this object to perform the request and report on the success or failure of the operation.

## Topics

### Accessing the request data

- [`request`](avassetresourceloadingrequest/request.md) — The URL request object for the resource.
- [`requestor`](avassetresourceloadingrequest/requestor.md) — The asset resource requestor that made the request.
- [`contentInformationRequest`](avassetresourceloadingrequest/contentinformationrequest.md) — The information for a requested resource.
- [`dataRequest`](avassetresourceloadingrequest/datarequest.md) — The range of requested resource data.
- [`redirect`](avassetresourceloadingrequest/redirect.md) — An URL request instance if the loading request was redirected.
- [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](avassetresourceloadingrequest/streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md) — Obtains key request data for a specific combination of application and content. *(deprecated)*
- [`persistentContentKey(fromKeyVendorResponse:options:)`](avassetresourceloadingrequest/persistentcontentkey(fromkeyvendorresponse_options_)~906ad0.md) — Obtains a persistable content key from a context. *(deprecated)*
- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*

### Reporting the result of the request

- [`response`](avassetresourceloadingrequest/response.md) — The URL response for the loading request.
- [`finishLoading()`](avassetresourceloadingrequest/finishloading().md) — Causes the receiver to treat the processing of the request as complete.
- [`isCancelled`](avassetresourceloadingrequest/iscancelled.md) — A Boolean value that indicates whether the request has been cancelled.
- [`finishLoading(with:)`](avassetresourceloadingrequest/finishloading(with_)~9766a1.md) — Causes the receiver to handle the failure to load a resource for which a resource loader’s delegate took responsibility.
- [`isFinished`](avassetresourceloadingrequest/isfinished.md) — A Boolean value that indicates whether loading of the resource has finished.
- [`finishLoading(with:data:redirect:)`](avassetresourceloadingrequest/finishloading(with_data_redirect_)~929036.md) — Causes the receiver to finish loading a resource for which a resource loader’s delegate took responsibility . *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVAssetResourceRenewalRequest`](avassetresourcerenewalrequest.md) — An object that encapsulates information about a resource request from a resource loader to renew a previously issued request.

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
- [`AVAssetResourceRenewalRequest`](avassetresourcerenewalrequest.md) — An object that encapsulates information about a resource request from a resource loader to renew a previously issued request.
- [`AVAssetResourceLoadingRequestor`](avassetresourceloadingrequestor.md) — An object that contains information about the originator of a resource-loading request.
- [`AVAssetResourceLoadingDataRequest`](avassetresourceloadingdatarequest.md) — An object for requesting data from a resource that an asset resource-loading request references.
- [`AVAssetResourceLoadingContentInformationRequest`](avassetresourceloadingcontentinformationrequest.md) — A query for retrieving essential information about a resource that an asset resource-loading request references.
