---
title: "stringWithContentsOfFile:encoding:error:"
path: /documentation/foundation/nsstring/stringwithcontentsoffile:encoding:error:
url: https://developer.apple.com/documentation/foundation/nsstring/stringwithcontentsoffile:encoding:error:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringWithContentsOfFile:encoding:error:

*Type Method*

Returns a string created by reading data from the file at a given path interpreted using a given encoding.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) stringWithContentsOfFile:(NSString *) path encoding:(NSStringEncoding) enc error:(NSError **) error;
```

## Parameters

- `path`: A path to a file.
- `enc`: The encoding of the file at `path`. For possible values, see [`NSStringEncoding`](../nsstringencoding.md).
- `error`: If an error occurs, upon returns contains an `NSError` object that describes the problem. If you are not interested in possible errors, pass in `NULL`.

## Return Value

A string created by reading data from the file named by `path` using the encoding, `enc`. If the file can’t be opened or there is an encoding error, returns `nil`.

## See Also

### Creating and Initializing a String from a File

- [`init(contentsOfFile:encoding:)`](init(contentsoffile_encoding_)~ab240c.md) — Returns an `NSString` object initialized by reading data from the file at a given path using a given encoding.
- [`stringWithContentsOfFile:usedEncoding:error:`](stringwithcontentsoffile_usedencoding_error_~fb0a90.md) — Returns a string created by reading data from the file at a given path and returns by reference the encoding used to interpret the file.
- [`init(contentsOfFile:usedEncoding:)`](init(contentsoffile_usedencoding_)~6e9ca0.md) — Returns an `NSString` object initialized by reading data from the file at a given path and returns by reference the encoding used to interpret the characters.
