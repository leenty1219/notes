---
title: "CGDataProviderSkipForwardCallback"
path: /documentation/coregraphics/cgdataproviderskipforwardcallback
url: https://developer.apple.com/documentation/coregraphics/cgdataproviderskipforwardcallback
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGDataProviderSkipForwardCallback

*Type Alias*

A callback function that advances the current position in the data stream supplied by the provider.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGDataProviderSkipForwardCallback = (UnsafeMutableRawPointer?, off_t) -> off_t
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(version:getBytes:skipForward:rewind:releaseInfo:)`](cgdataprovidersequentialcallbacks/init(version_getbytes_skipforward_rewind_releaseinfo_)~e46537.md).
- `count`: The number of bytes to skip.

## Return Value

The number of bytes that were actually skipped.

## Discussion

When Core Graphics needs to advance forward in the provider’s data stream, your function is called.

## See Also

### Creating Sequential-Access Data Providers

- [`init(sequentialInfo:callbacks:)`](cgdataprovider/init(sequentialinfo_callbacks_)~3d341d.md) — Creates a sequential-access data provider.
- [`CGDataProviderSequentialCallbacks`](cgdataprovidersequentialcallbacks.md) — Defines a structure containing pointers to client-defined callback functions that manage the sending of data for a sequential-access data provider.
- [`CGDataProviderRewindCallback`](cgdataproviderrewindcallback.md) — A callback function that moves the current position in the data stream back to the beginning.
- [`CGDataProviderGetBytesCallback`](cgdataprovidergetbytescallback.md) — A callback function that copies from a provider data stream into a Core Graphics buffer.
- [`CGDataProviderReleaseInfoCallback`](cgdataproviderreleaseinfocallback.md) — A callback function that releases any private data or resources associated with the data provider.
