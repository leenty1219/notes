---
title: "CFConvertFloat64SwappedToHost(_:)"
path: /documentation/corefoundation/cfconvertfloat64swappedtohost(_:)
url: https://developer.apple.com/documentation/corefoundation/cfconvertfloat64swappedtohost(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFConvertFloat64SwappedToHost(_:)

*Function*

Converts a 64-bit float from a platform-independent format to the host’s native byte order.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFConvertFloat64SwappedToHost(_ arg: CFSwappedFloat64) -> Float64
```

## Parameters

- `arg`: A structure holding the real value to convert.

## Return Value

The real value in the host’s native format.

## See Also

### Core Foundation Byte Order Utilities Miscellaneous Functions

- [`CFByteOrderGetCurrent()`](cfbyteordergetcurrent().md) — Returns the byte order of the current computer.
- [`CFConvertDoubleHostToSwapped(_:)`](cfconvertdoublehosttoswapped(__)~c2b4bc.md) — Converts a 64-bit double from the host’s native byte order to a platform-independent format.
- [`CFConvertDoubleSwappedToHost(_:)`](cfconvertdoubleswappedtohost(__)~1165a9.md) — Converts a 64-bit double from a platform-independent format to the host’s native byte order.
- [`CFConvertFloat32HostToSwapped(_:)`](cfconvertfloat32hosttoswapped(__)~bd8f5f.md) — Converts a 32-bit float from the host’s native byte order to a platform-independent format.
- [`CFConvertFloat32SwappedToHost(_:)`](cfconvertfloat32swappedtohost(__)~1a7727.md) — Converts a 32-bit float from a platform-independent format to the host’s native byte order.
- [`CFConvertFloat64HostToSwapped(_:)`](cfconvertfloat64hosttoswapped(__)~397439.md) — Converts a 64-bit float from the host’s native byte order to a platform-independent format.
- [`CFConvertFloatHostToSwapped(_:)`](cfconvertfloathosttoswapped(__)~5c0faf.md) — Converts a 32-bit float from the host’s native byte order to a platform-independent format.
- [`CFConvertFloatSwappedToHost(_:)`](cfconvertfloatswappedtohost(__)~989445.md) — Converts a 32-bit float from a platform-independent format to the host’s native byte order.
- [`CFSwapInt16(_:)`](cfswapint16(__)~29faa8.md) — Swaps the bytes of a 16-bit integer.
- [`CFSwapInt16BigToHost(_:)`](cfswapint16bigtohost(__)~8257db.md) — Converts a 16-bit integer from big-endian format to the host’s native byte order.
- [`CFSwapInt16HostToBig(_:)`](cfswapint16hosttobig(__)~362eed.md) — Converts a 16-bit integer from the host’s native byte order to big-endian format.
- [`CFSwapInt16HostToLittle(_:)`](cfswapint16hosttolittle(__)~fa79f4.md) — Converts a 16-bit integer from the host’s native byte order to little-endian format.
- [`CFSwapInt16LittleToHost(_:)`](cfswapint16littletohost(__)~fc9de0.md) — Converts a 16-bit integer from little-endian format to the host’s native byte order.
- [`CFSwapInt32(_:)`](cfswapint32(__)~6494fd.md) — Swaps the bytes of a 32-bit integer.
- [`CFSwapInt32BigToHost(_:)`](cfswapint32bigtohost(__)~30852b.md) — Converts a 32-bit integer from big-endian format to the host’s native byte order.
