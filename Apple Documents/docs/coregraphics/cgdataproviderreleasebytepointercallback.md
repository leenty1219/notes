---
title: "CGDataProviderReleaseBytePointerCallback"
path: /documentation/coregraphics/cgdataproviderreleasebytepointercallback
url: https://developer.apple.com/documentation/coregraphics/cgdataproviderreleasebytepointercallback
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGDataProviderReleaseBytePointerCallback

*Type Alias*

A callback function that releases the pointer Core Graphics obtained by calling [`CGDataProviderGetBytePointerCallback`](cgdataprovidergetbytepointercallback.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGDataProviderReleaseBytePointerCallback = (UnsafeMutableRawPointer?, UnsafeRawPointer) -> Void
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions.  This is the same pointer you supplied to `CGDataProviderCreateDirectAccess`.
- `pointer`: A pointer to your provider data. This is the same pointer you returned in [`CGDataProviderGetBytePointerCallback`](cgdataprovidergetbytepointercallback.md).

## Discussion

When Core Graphics no longer needs direct access to your provider data, your function is called. You may safely modify, move, or release your provider data at this time.

For information on how to associate your function with a direct-access data provider, see `CGDataProviderCreateDirectAccess` and `CGDataProviderDirectAccessCallbacks`.

## See Also

### Creating Direct-Access Data Providers

- [`init(directInfo:size:callbacks:)`](cgdataprovider/init(directinfo_size_callbacks_)~1fab71.md) — Creates a direct-access data provider.
- [`init(data:)`](cgdataprovider/init(data_)~bd64cf.md) — Creates a data provider that reads from a CFData object.
- [`init(url:)`](cgdataprovider/init(url_)~0e5440.md) — Creates a direct-access data provider that uses a URL to supply data.
- [`init(dataInfo:data:size:releaseData:)`](cgdataprovider/init(datainfo_data_size_releasedata_)~f51924.md) — Creates a direct-access data provider that uses data your program supplies.
- [`init(filename:)`](cgdataprovider/init(filename_)~2d734d.md) — Creates a direct-access data provider that uses a file to supply data.
- [`CGDataProviderDirectCallbacks`](cgdataproviderdirectcallbacks.md) — Defines pointers to client-defined callback functions that manage the sending of data for a direct-access data provider.
- [`CGDataProviderGetBytePointerCallback`](cgdataprovidergetbytepointercallback.md) — A callback function that returns a generic pointer to the provider data.
- [`CGDataProviderGetBytesAtPositionCallback`](cgdataprovidergetbytesatpositioncallback.md) — A callback function that copies data from the provider into a Core Graphics buffer.
- [`CGDataProviderReleaseInfoCallback`](cgdataproviderreleaseinfocallback.md) — A callback function that releases any private data or resources associated with the data provider.
- [`CGDataProviderReleaseDataCallback`](cgdataproviderreleasedatacallback.md) — A callback function that releases data you supply to the function [`init(dataInfo:data:size:releaseData:)`](cgdataprovider/init(datainfo_data_size_releasedata_)~f51924.md).
