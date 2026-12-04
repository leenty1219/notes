---
title: "write(_:maxLength:)"
path: /documentation/foundation/outputstream/write(_:maxlength:)
url: https://developer.apple.com/documentation/foundation/outputstream/write(_:maxlength:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# write(_:maxLength:)

*Instance Method*

Writes the contents of a provided data buffer to the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func write(_ buffer: UnsafePointer<UInt8>, maxLength len: Int) -> Int
```

## Parameters

- `buffer`: The data to write.
- `len`: The length of the data buffer, in bytes.

  > **Important**
>
>  The behavior of this method is undefined if you pass a negative or zero number.

## Return Value

A number indicating the outcome of the operation:

- A positive number indicates the number of bytes written.
- `0` indicates that a fixed-length stream and has reached its capacity.
- `-1` means that the operation failed; more information about the error can be obtained with [`streamError`](../stream/streamerror.md).

## Mentioned in

- [Uploading streams of data](../uploading-streams-of-data.md)

## See Also

### Using Streams

- [`hasSpaceAvailable`](hasspaceavailable.md) — A boolean value that indicates whether the receiver can be written to.
