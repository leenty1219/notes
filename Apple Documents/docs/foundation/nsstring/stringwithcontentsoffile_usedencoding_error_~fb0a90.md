---
title: "stringWithContentsOfFile:usedEncoding:error:"
path: /documentation/foundation/nsstring/stringwithcontentsoffile:usedencoding:error:
url: https://developer.apple.com/documentation/foundation/nsstring/stringwithcontentsoffile:usedencoding:error:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringWithContentsOfFile:usedEncoding:error:

*Type Method*

Returns a string created by reading data from the file at a given path and returns by reference the encoding used to interpret the file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) stringWithContentsOfFile:(NSString *) path usedEncoding:(NSStringEncoding *) enc error:(NSError **) error;
```

## Parameters

- `path`: A path to a file.
- `enc`: Upon return, if the file is read successfully, contains the encoding used to interpret the file at `path`. For possible values, see [`NSStringEncoding`](../nsstringencoding.md).
- `error`: If an error occurs, upon returns contains an `NSError` object that describes the problem. If you are not interested in possible errors, you may pass in `NULL`.

## Return Value

A string created by reading data from the file named by `path`. If the file can’t be opened or there is an encoding error, returns `nil`.

## Discussion

This method attempts to determine the encoding of the file at `path`.

## See Also

### Creating and Initializing a String from a File

- [`stringWithContentsOfFile:encoding:error:`](stringwithcontentsoffile_encoding_error_~75884e.md) — Returns a string created by reading data from the file at a given path interpreted using a given encoding.
- [`init(contentsOfFile:encoding:)`](init(contentsoffile_encoding_)~ab240c.md) — Returns an `NSString` object initialized by reading data from the file at a given path using a given encoding.
- [`init(contentsOfFile:usedEncoding:)`](init(contentsoffile_usedencoding_)~6e9ca0.md) — Returns an `NSString` object initialized by reading data from the file at a given path and returns by reference the encoding used to interpret the characters.
