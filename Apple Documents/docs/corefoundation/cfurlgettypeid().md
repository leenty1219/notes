---
title: "CFURLGetTypeID()"
path: /documentation/corefoundation/cfurlgettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfurlgettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLGetTypeID()

*Function*

Returns the type identifier for the `CFURL` opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the `CFURL` opaque type.

## See Also

### Getting URL Properties

- [`CFURLGetBaseURL(_:)`](cfurlgetbaseurl(__)~f57e30.md) — Returns the base URL of a given URL if it exists.
- [`CFURLGetBytes(_:_:_:)`](cfurlgetbytes(______)~d56dc4.md) — Returns by reference the byte representation of a URL object.
- [`CFURLGetByteRangeForComponent(_:_:_:)`](cfurlgetbyterangeforcomponent(______)~3f9b82.md) — Returns the range of the specified component in the bytes of a URL.
- [`CFURLResourceIsReachable(_:_:)`](cfurlresourceisreachable(____)~6491e0.md) — Returns whether the resource pointed to by a file URL can be reached.
