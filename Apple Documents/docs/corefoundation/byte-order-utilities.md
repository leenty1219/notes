---
title: "Byte-Order Utilities"
path: /documentation/corefoundation/byte-order-utilities
url: https://developer.apple.com/documentation/corefoundation/byte-order-utilities
kind: collectionGroup
module: Core Foundation
---

# Byte-Order Utilities

*API Collection*

## Overview

When handling binary data transmitted or shared across platforms, you need be concerned with how each platform stores numerical values. A platform stores values either in big-endian or little-endian format. On big-endian machines, such as PowerPC machines, values are stored with the most-significant bytes first in memory; on little-endian machines, such as Pentium machines, values are stored with the least-significant bytes first. A multibyte value transmitted to a platform with a different format will be misinterpreted if it is not converted properly by one of the computers.

You identify the native format of the current platform using the [`CFByteOrderGetCurrent()`](cfbyteordergetcurrent().md) function. Use functions such as [`CFSwapInt32BigToHost(_:)`](cfswapint32bigtohost(__)~30852b.md) and [`CFConvertFloat32HostToSwapped(_:)`](cfconvertfloat32hosttoswapped(__)~bd8f5f.md) to convert values between different byte order formats.

## Topics

### Core Foundation Byte Order Utilities Miscellaneous Functions

- [`CFByteOrderGetCurrent()`](cfbyteordergetcurrent().md) — Returns the byte order of the current computer.
- [`CFConvertDoubleHostToSwapped(_:)`](cfconvertdoublehosttoswapped(__)~c2b4bc.md) — Converts a 64-bit double from the host’s native byte order to a platform-independent format.
- [`CFConvertDoubleSwappedToHost(_:)`](cfconvertdoubleswappedtohost(__)~1165a9.md) — Converts a 64-bit double from a platform-independent format to the host’s native byte order.
- [`CFConvertFloat32HostToSwapped(_:)`](cfconvertfloat32hosttoswapped(__)~bd8f5f.md) — Converts a 32-bit float from the host’s native byte order to a platform-independent format.
- [`CFConvertFloat32SwappedToHost(_:)`](cfconvertfloat32swappedtohost(__)~1a7727.md) — Converts a 32-bit float from a platform-independent format to the host’s native byte order.
- [`CFConvertFloat64HostToSwapped(_:)`](cfconvertfloat64hosttoswapped(__)~397439.md) — Converts a 64-bit float from the host’s native byte order to a platform-independent format.
- [`CFConvertFloat64SwappedToHost(_:)`](cfconvertfloat64swappedtohost(__)~029fd8.md) — Converts a 64-bit float from a platform-independent format to the host’s native byte order.
- [`CFConvertFloatHostToSwapped(_:)`](cfconvertfloathosttoswapped(__)~5c0faf.md) — Converts a 32-bit float from the host’s native byte order to a platform-independent format.
- [`CFConvertFloatSwappedToHost(_:)`](cfconvertfloatswappedtohost(__)~989445.md) — Converts a 32-bit float from a platform-independent format to the host’s native byte order.
- [`CFSwapInt16(_:)`](cfswapint16(__)~29faa8.md) — Swaps the bytes of a 16-bit integer.
- [`CFSwapInt16BigToHost(_:)`](cfswapint16bigtohost(__)~8257db.md) — Converts a 16-bit integer from big-endian format to the host’s native byte order.
- [`CFSwapInt16HostToBig(_:)`](cfswapint16hosttobig(__)~362eed.md) — Converts a 16-bit integer from the host’s native byte order to big-endian format.
- [`CFSwapInt16HostToLittle(_:)`](cfswapint16hosttolittle(__)~fa79f4.md) — Converts a 16-bit integer from the host’s native byte order to little-endian format.
- [`CFSwapInt16LittleToHost(_:)`](cfswapint16littletohost(__)~fc9de0.md) — Converts a 16-bit integer from little-endian format to the host’s native byte order.
- [`CFSwapInt32(_:)`](cfswapint32(__)~6494fd.md) — Swaps the bytes of a 32-bit integer.
- [`CFSwapInt32BigToHost(_:)`](cfswapint32bigtohost(__)~30852b.md) — Converts a 32-bit integer from big-endian format to the host’s native byte order.
- [`CFSwapInt32HostToBig(_:)`](cfswapint32hosttobig(__)~4aad39.md) — Converts a 32-bit integer from the host’s native byte order to big-endian format.
- [`CFSwapInt32HostToLittle(_:)`](cfswapint32hosttolittle(__)~975769.md) — Converts a 32-bit integer from the host’s native byte order to little-endian format.
- [`CFSwapInt32LittleToHost(_:)`](cfswapint32littletohost(__)~7eb7aa.md) — Converts a 32-bit integer from little-endian format to the host’s native byte order.
- [`CFSwapInt64(_:)`](cfswapint64(__)~62f45a.md) — Swaps the bytes of a 64-bit integer.
- [`CFSwapInt64BigToHost(_:)`](cfswapint64bigtohost(__)~50f7f3.md) — Converts a 64-bit integer from big-endian format to the host’s native byte order.
- [`CFSwapInt64HostToBig(_:)`](cfswapint64hosttobig(__)~13d843.md) — Converts a 64-bit integer from the host’s native byte order to big-endian format.
- [`CFSwapInt64HostToLittle(_:)`](cfswapint64hosttolittle(__)~d5e2b2.md) — Converts a 64-bit integer from the host’s native byte order to little-endian format.
- [`CFSwapInt64LittleToHost(_:)`](cfswapint64littletohost(__)~fed756.md) — Converts a 64-bit integer from little-endian format to the host’s native byte order.

### Data Types

- [`CFSwappedFloat32`](cfswappedfloat32.md) — Structure holding a 32-bit float value in a platform-independentbyte order.
- [`CFSwappedFloat64`](cfswappedfloat64.md) — Structure holding a 64-bit float value in a platform-independentbyte order.

### Constants

- [`CFByteOrder`](cfbyteorder.md) — Flags that identify byte order.

## See Also

### Related Documentation

- [Memory Management Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/CFMemoryMgmt.html#//apple_ref/doc/uid/10000127i)

### Utilities

- [Base Utilities](base-utilities.md)
- [Core Foundation URL Access Utilities](core-foundation-url-access-utilities.md)
- [Preferences Utilities](preferences-utilities.md)
- [Socket Name Server Utilities](socket-name-server-utilities.md)
- [Time Utilities](time-utilities.md)
