---
title: "CGDataProviderDirectCallbacks"
path: /documentation/coregraphics/cgdataproviderdirectcallbacks
url: https://developer.apple.com/documentation/coregraphics/cgdataproviderdirectcallbacks
kind: struct
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGDataProviderDirectCallbacks

*Structure*

Defines pointers to client-defined callback functions that manage the sending of data for a direct-access data provider.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGDataProviderDirectCallbacks
```

## Overview

You supply a [`CGDataProviderDirectCallbacks`](cgdataproviderdirectcallbacks.md) structure to the function [`init(directInfo:size:callbacks:)`](cgdataprovider/init(directinfo_size_callbacks_)~1fab71.md) to create a data provider for direct access. The functions specified by the [`CGDataProviderDirectCallbacks`](cgdataproviderdirectcallbacks.md) structure are responsible for copying data a block at a time to a memory buffer for Core Graphics to use. The functions are also responsible for handling the data provider’s basic memory management. For the callback to work, one of the `getBytePointer` and `getBytesAtPosition` parameters must be non-`NULL`. If both are non-`NULL`, then `getBytePointer` is used to access the data.

## Topics

### Initializers

- [`init()`](cgdataproviderdirectcallbacks/init().md)
- [`init(version:getBytePointer:releaseBytePointer:getBytesAtPosition:releaseInfo:)`](cgdataproviderdirectcallbacks/init(version_getbytepointer_releasebytepointer_getbytesatposition_releaseinfo_)~3fd848.md)

### Instance Properties

- [`getBytePointer`](cgdataproviderdirectcallbacks/getbytepointer.md) — A pointer to a function that returns a pointer to the provider’s data. For more information, see [`CGDataProviderGetBytePointerCallback`](cgdataprovidergetbytepointercallback.md).
- [`getBytesAtPosition`](cgdataproviderdirectcallbacks/getbytesatposition.md) — A pointer to a function that copies data from the provider.
- [`releaseBytePointer`](cgdataproviderdirectcallbacks/releasebytepointer.md) — A pointer to a function that Core Graphics calls to release a pointer to the provider’s data. For more information, see [`CGDataProviderReleaseBytePointerCallback`](cgdataproviderreleasebytepointercallback.md).
- [`releaseInfo`](cgdataproviderdirectcallbacks/releaseinfo.md) — A pointer to a function that handles clean-up for the data provider, or `NULL`. For more information, see [`CGDataProviderReleaseInfoCallback`](cgdataproviderreleaseinfocallback.md).
- [`version`](cgdataproviderdirectcallbacks/version.md) — The version of this structure. It should be set to 0.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Creating Direct-Access Data Providers

- [`init(directInfo:size:callbacks:)`](cgdataprovider/init(directinfo_size_callbacks_)~1fab71.md) — Creates a direct-access data provider.
- [`init(data:)`](cgdataprovider/init(data_)~bd64cf.md) — Creates a data provider that reads from a CFData object.
- [`init(url:)`](cgdataprovider/init(url_)~0e5440.md) — Creates a direct-access data provider that uses a URL to supply data.
- [`init(dataInfo:data:size:releaseData:)`](cgdataprovider/init(datainfo_data_size_releasedata_)~f51924.md) — Creates a direct-access data provider that uses data your program supplies.
- [`init(filename:)`](cgdataprovider/init(filename_)~2d734d.md) — Creates a direct-access data provider that uses a file to supply data.
- [`CGDataProviderGetBytePointerCallback`](cgdataprovidergetbytepointercallback.md) — A callback function that returns a generic pointer to the provider data.
- [`CGDataProviderGetBytesAtPositionCallback`](cgdataprovidergetbytesatpositioncallback.md) — A callback function that copies data from the provider into a Core Graphics buffer.
- [`CGDataProviderReleaseBytePointerCallback`](cgdataproviderreleasebytepointercallback.md) — A callback function that releases the pointer Core Graphics obtained by calling [`CGDataProviderGetBytePointerCallback`](cgdataprovidergetbytepointercallback.md).
- [`CGDataProviderReleaseInfoCallback`](cgdataproviderreleaseinfocallback.md) — A callback function that releases any private data or resources associated with the data provider.
- [`CGDataProviderReleaseDataCallback`](cgdataproviderreleasedatacallback.md) — A callback function that releases data you supply to the function [`init(dataInfo:data:size:releaseData:)`](cgdataprovider/init(datainfo_data_size_releasedata_)~f51924.md).
