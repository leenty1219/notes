---
title: "CFStringGetMaximumSizeOfFileSystemRepresentation(_:)"
path: /documentation/corefoundation/cfstringgetmaximumsizeoffilesystemrepresentation(_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringgetmaximumsizeoffilesystemrepresentation(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetMaximumSizeOfFileSystemRepresentation(_:)

*Function*

Determines the upper bound on the number of bytes required to hold the file system representation of the string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetMaximumSizeOfFileSystemRepresentation(_ string: CFString!) -> CFIndex
```

## Parameters

- `string`: The string to convert.

## Return Value

The upper bound on the number of bytes required to hold the file system representation of the string.

## Discussion

The result is returned quickly as a rough approximation, and could be much larger than the actual space required. The result includes space for the zero termination. If you are allocating a buffer for long-term storage, you should reallocate it to be the right size after calling [`CFStringGetFileSystemRepresentation(_:_:_:)`](cfstringgetfilesystemrepresentation(______)~bac9be.md).

## See Also

### String File System Representations

- [`CFStringCreateWithFileSystemRepresentation(_:_:)`](cfstringcreatewithfilesystemrepresentation(____)~2fe805.md) — Creates a CFString from a zero-terminated POSIX file system representation.
- [`CFStringGetFileSystemRepresentation(_:_:_:)`](cfstringgetfilesystemrepresentation(______)~bac9be.md) — Extracts the contents of a string as a `NULL`-terminated 8-bit string appropriate for passing to POSIX APIs.
