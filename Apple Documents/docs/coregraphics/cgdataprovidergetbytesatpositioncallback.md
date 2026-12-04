---
title: "CGDataProviderGetBytesAtPositionCallback"
path: /documentation/coregraphics/cgdataprovidergetbytesatpositioncallback
url: https://developer.apple.com/documentation/coregraphics/cgdataprovidergetbytesatpositioncallback
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGDataProviderGetBytesAtPositionCallback

*Type Alias*

A callback function that copies data from the provider into a Core Graphics buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGDataProviderGetBytesAtPositionCallback = (UnsafeMutableRawPointer?, UnsafeMutableRawPointer, off_t, Int) -> Int
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(directInfo:size:callbacks:)`](cgdataprovider/init(directinfo_size_callbacks_)~1fab71.md).
- `buffer`: The Core Graphics buffer into which you copy the specified number of bytes.
- `position`: Specifies the relative location in the data provider at which to begin copying data.
- `count`: The number of bytes to copy.

## Return Value

The number of bytes copied. If no more data can be written to the buffer, you should return 0.

## Discussion

When Core Graphics is ready to receive data from the provider, your function is called.

## See Also

### Creating Direct-Access Data Providers

- [`init(directInfo:size:callbacks:)`](cgdataprovider/init(directinfo_size_callbacks_)~1fab71.md) — Creates a direct-access data provider.
- [`init(data:)`](cgdataprovider/init(data_)~bd64cf.md) — Creates a data provider that reads from a CFData object.
- [`init(url:)`](cgdataprovider/init(url_)~0e5440.md) — Creates a direct-access data provider that uses a URL to supply data.
- [`init(dataInfo:data:size:releaseData:)`](cgdataprovider/init(datainfo_data_size_releasedata_)~f51924.md) — Creates a direct-access data provider that uses data your program supplies.
- [`init(filename:)`](cgdataprovider/init(filename_)~2d734d.md) — Creates a direct-access data provider that uses a file to supply data.
- [`CGDataProviderDirectCallbacks`](cgdataproviderdirectcallbacks.md) — Defines pointers to client-defined callback functions that manage the sending of data for a direct-access data provider.
- [`CGDataProviderGetBytePointerCallback`](cgdataprovidergetbytepointercallback.md) — A callback function that returns a generic pointer to the provider data.
- [`CGDataProviderReleaseBytePointerCallback`](cgdataproviderreleasebytepointercallback.md) — A callback function that releases the pointer Core Graphics obtained by calling [`CGDataProviderGetBytePointerCallback`](cgdataprovidergetbytepointercallback.md).
- [`CGDataProviderReleaseInfoCallback`](cgdataproviderreleaseinfocallback.md) — A callback function that releases any private data or resources associated with the data provider.
- [`CGDataProviderReleaseDataCallback`](cgdataproviderreleasedatacallback.md) — A callback function that releases data you supply to the function [`init(dataInfo:data:size:releaseData:)`](cgdataprovider/init(datainfo_data_size_releasedata_)~f51924.md).
