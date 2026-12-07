---
title: "CFURLGetBytes(_:_:_:)"
path: /documentation/corefoundation/cfurlgetbytes(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlgetbytes(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLGetBytes(_:_:_:)

*Function*

Returns by reference the byte representation of a URL object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLGetBytes(_ url: CFURL!, _ buffer: UnsafeMutablePointer<UInt8>!, _ bufferLength: CFIndex) -> CFIndex
```

## Parameters

- `url`: The URL object to convert to a byte representation.
- `buffer`: The buffer where you want the bytes to be placed. If the buffer is of insufficient size, returns `-1` and no bytes are placed in buffer. If `NULL` the needed length is computed and returned. The returned bytes are the original bytes from which the URL was created (*not* including the base URL). If the URL was created from a string, the bytes are the bytes of the string encoded via UTF-8.
- `bufferLength`: The number of bytes in `buffer`.

## Return Value

Returns the number of bytes in `buffer` that were filled. If the buffer is of insufficient size, returns `-1`.

## See Also

### Getting URL Properties

- [`CFURLGetBaseURL(_:)`](cfurlgetbaseurl(__)~f57e30.md) — Returns the base URL of a given URL if it exists.
- [`CFURLGetByteRangeForComponent(_:_:_:)`](cfurlgetbyterangeforcomponent(______)~3f9b82.md) — Returns the range of the specified component in the bytes of a URL.
- [`CFURLGetTypeID()`](cfurlgettypeid().md) — Returns the type identifier for the `CFURL` opaque type.
- [`CFURLResourceIsReachable(_:_:)`](cfurlresourceisreachable(____)~6491e0.md) — Returns whether the resource pointed to by a file URL can be reached.
