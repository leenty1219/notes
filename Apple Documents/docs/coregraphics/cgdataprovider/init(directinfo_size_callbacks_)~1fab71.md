---
title: "init(directInfo:size:callbacks:)"
path: /documentation/coregraphics/cgdataprovider/init(directinfo:size:callbacks:)
url: https://developer.apple.com/documentation/coregraphics/cgdataprovider/init(directinfo:size:callbacks:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(directInfo:size:callbacks:)

*Initializer*

Creates a direct-access data provider.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(directInfo info: UnsafeMutableRawPointer?, size: off_t, callbacks: UnsafePointer<CGDataProviderDirectCallbacks>)
```

## Parameters

- `info`: A pointer to data of any type or `NULL`. When Core Graphics calls the functions specified in the `callbacks` parameter, it sends each of the functions this pointer.
- `size`: The number of bytes of data to provide.
- `callbacks`: A pointer to a [`CGDataProviderDirectCallbacks`](../cgdataproviderdirectcallbacks.md) structure that specifies the callback functions you implement to handle the data provider’s basic memory management.

## Return Value

A new data provider. In Objective-C, you’re responsible for releasing this object using [`CGDataProviderRelease`](../cgdataproviderrelease.md).

## Discussion

You use this function to create a direct-access data provider that uses callback functions to read data from your program in a single block.

## See Also

### Creating Direct-Access Data Providers

- [`init(data:)`](init(data_)~bd64cf.md) — Creates a data provider that reads from a CFData object.
- [`init(url:)`](init(url_)~0e5440.md) — Creates a direct-access data provider that uses a URL to supply data.
- [`init(dataInfo:data:size:releaseData:)`](init(datainfo_data_size_releasedata_)~f51924.md) — Creates a direct-access data provider that uses data your program supplies.
- [`init(filename:)`](init(filename_)~2d734d.md) — Creates a direct-access data provider that uses a file to supply data.
- [`CGDataProviderDirectCallbacks`](../cgdataproviderdirectcallbacks.md) — Defines pointers to client-defined callback functions that manage the sending of data for a direct-access data provider.
- [`CGDataProviderGetBytePointerCallback`](../cgdataprovidergetbytepointercallback.md) — A callback function that returns a generic pointer to the provider data.
- [`CGDataProviderGetBytesAtPositionCallback`](../cgdataprovidergetbytesatpositioncallback.md) — A callback function that copies data from the provider into a Core Graphics buffer.
- [`CGDataProviderReleaseBytePointerCallback`](../cgdataproviderreleasebytepointercallback.md) — A callback function that releases the pointer Core Graphics obtained by calling [`CGDataProviderGetBytePointerCallback`](../cgdataprovidergetbytepointercallback.md).
- [`CGDataProviderReleaseInfoCallback`](../cgdataproviderreleaseinfocallback.md) — A callback function that releases any private data or resources associated with the data provider.
- [`CGDataProviderReleaseDataCallback`](../cgdataproviderreleasedatacallback.md) — A callback function that releases data you supply to the function [`init(dataInfo:data:size:releaseData:)`](init(datainfo_data_size_releasedata_)~f51924.md).
