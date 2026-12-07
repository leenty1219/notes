---
title: "NSURLDownload"
path: /documentation/foundation/nsurldownload
url: https://developer.apple.com/documentation/foundation/nsurldownload
kind: class
module: Foundation
platforms: "macOS 10.2+"
---

# NSURLDownload

*Class*

An object that downloads a resource asynchronously and saves the data to a file.

**Availability:** macOS 10.2+

```swift
class NSURLDownload
```

## Overview

> **Important**
>
>  This API is considered legacy. Use [`URLSession`](urlsession.md) instead.

The interface for [`NSURLDownload`](nsurldownload.md) provides methods to initialize a download, set the destination path and cancel loading the request.

The delegate object assigned to each instance of this class should implement the methods defined by the [`NSURLDownloadDelegate`](nsurldownloaddelegate.md) protocol. These methods provide the delegate with the current status of in-progress asynchronous downloads and allow the delegate to customize the URL loading process. These delegate methods are called on the thread that started the asynchronous load operation for the associated [`NSURLDownload`](nsurldownload.md) object.

## Topics

### Creating and configuring a download instance

- [`init(request:delegate:)`](nsurldownload/init(request_delegate_)~e2743d.md) — Returns an initialized URL download for a URL request and begins to download the data for the request. *(deprecated)*
- [`setDestination(_:allowOverwrite:)`](nsurldownload/setdestination(__allowoverwrite_)~d80b6b.md) — Sets the destination path of the downloaded file.

### Resuming partial downloads

- [`canResumeDownloadDecoded(withEncodingMIMEType:)`](nsurldownload/canresumedownloaddecoded(withencodingmimetype_)~d6b00a.md) — Returns whether a URL download object can resume a download that was decoded with the specified MIME type.
- [`init(resumeData:delegate:path:)`](nsurldownload/init(resumedata_delegate_path_)~a8e1d3.md) — Returns an initialized NSURLDownload object that will resume downloading the specified data to the specified file and begins the download. *(deprecated)*
- [`resumeData`](nsurldownload/resumedata.md) — Returns the resume data for a download that is not yet complete.
- [`deletesFileUponFailure`](nsurldownload/deletesfileuponfailure.md) — Returns whether the receiver deletes partially downloaded files when a download stops prematurely.

### Canceling a download

- [`cancel()`](nsurldownload/cancel().md) — Cancels the receiver’s download and deletes the downloaded file.

### Getting download properties

- [`request`](nsurldownload/request.md) — Returns the request that initiated the receiver’s download.
- [`deletesFileUponFailure`](nsurldownload/deletesfileuponfailure.md) — Returns whether the receiver deletes partially downloaded files when a download stops prematurely.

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

## See Also

### URL Download

- [`NSURLDownloadDelegate`](nsurldownloaddelegate.md) — A protocol that URL download delegates implement to interact with a URL download request.
