---
title: "CFStringGetFileSystemRepresentation(_:_:_:)"
path: /documentation/corefoundation/cfstringgetfilesystemrepresentation(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringgetfilesystemrepresentation(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetFileSystemRepresentation(_:_:_:)

*Function*

Extracts the contents of a string as a `NULL`-terminated 8-bit string appropriate for passing to POSIX APIs.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetFileSystemRepresentation(_ string: CFString!, _ buffer: UnsafeMutablePointer<CChar>!, _ maxBufLen: CFIndex) -> Bool
```

## Parameters

- `string`: The string to convert.
- `buffer`: The C string buffer into which to copy the string. The buffer must be at least `maxBufLen` bytes in length. On return, the buffer contains the converted characters.
- `maxBufLen`: The maximum length of the buffer.

## Return Value

`true` if the string is correctly converted; `false` if the conversion fails, or the results don’t fit into the buffer.

## Discussion

You can use [`CFStringGetMaximumSizeOfFileSystemRepresentation(_:)`](cfstringgetmaximumsizeoffilesystemrepresentation(__)~59d284.md) if you want to make sure the buffer is of sufficient length.

## See Also

### String File System Representations

- [`CFStringCreateWithFileSystemRepresentation(_:_:)`](cfstringcreatewithfilesystemrepresentation(____)~2fe805.md) — Creates a CFString from a zero-terminated POSIX file system representation.
- [`CFStringGetMaximumSizeOfFileSystemRepresentation(_:)`](cfstringgetmaximumsizeoffilesystemrepresentation(__)~59d284.md) — Determines the upper bound on the number of bytes required to hold the file system representation of the string.
