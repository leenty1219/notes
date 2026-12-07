---
title: "getCString(_:maxLength:encoding:)"
path: /documentation/foundation/nsstring/getcstring(_:maxlength:encoding:)
url: https://developer.apple.com/documentation/foundation/nsstring/getcstring(_:maxlength:encoding:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getCString(_:maxLength:encoding:)

*Instance Method*

Converts the string to a given encoding and stores it in a buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getCString(_ buffer: UnsafeMutablePointer<CChar>, maxLength maxBufferCount: Int, encoding: UInt) -> Bool
```

## Parameters

- `buffer`: Upon return, contains the converted C-string plus the `NULL` termination byte. The buffer must include room for `maxBufferCount` bytes.
- `maxBufferCount`: The maximum number of bytes in the string to return in buffer (*including* the `NULL` termination byte).
- `encoding`: The encoding for the returned C string. For possible values, see [`NSStringEncoding`](../nsstringencoding.md).

## Return Value

[`true`](../../swift/true.md) if the operation was successful, otherwise [`false`](../../swift/false.md). Returns [`false`](../../swift/false.md) if conversion is not possible due to encoding errors or if `buffer` is too small.

## Discussion

Note that in the treatment of the `maxBufferCount` argument, this method differs from the deprecated [`getCString(_:maxLength:)`](getcstring(__maxlength_)~161127.md) method which it replaces. (The buffer should include room for `maxBufferCount` bytes; this number should accommodate the expected size of the return value plus the `NULL` termination byte, which this method adds.)

You can use [`canBeConverted(to:)`](canbeconverted(to_)~0a3eff.md) to check whether a string can be losslessly converted to `encoding`. If it can’t, you can use [`data(using:allowLossyConversion:)`](data(using_allowlossyconversion_)~5198f9.md) to get a C-string representation using `encoding`, allowing some loss of information (note that the data returned by [`data(using:allowLossyConversion:)`](data(using_allowlossyconversion_)~5198f9.md) is not a strict C-string since it does not have a `NULL` terminator).

## See Also

### Related Documentation

- [`canBeConverted(to:)`](canbeconverted(to_)~0a3eff.md) — Returns a Boolean value that indicates whether the receiver can be converted to a given encoding without loss of information.

### Getting C Strings

- [`cString(using:)`](cstring(using_)~bb308b.md) — Returns a representation of the string as a C string using a given encoding.
- [`utf8String`](utf8string.md) — A null-terminated UTF8 representation of the string.
