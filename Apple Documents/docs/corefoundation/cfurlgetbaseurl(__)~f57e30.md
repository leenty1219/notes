---
title: "CFURLGetBaseURL(_:)"
path: /documentation/corefoundation/cfurlgetbaseurl(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlgetbaseurl(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLGetBaseURL(_:)

*Function*

Returns the base URL of a given URL if it exists.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLGetBaseURL(_ anURL: CFURL!) -> CFURL!
```

## Parameters

- `anURL`: The `CFURL` object to examine.

## Return Value

A `CFURL` object representing the base URL of `anURL`. Ownership follows the get rule. See [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Getting URL Properties

- [`CFURLGetBytes(_:_:_:)`](cfurlgetbytes(______)~d56dc4.md) — Returns by reference the byte representation of a URL object.
- [`CFURLGetByteRangeForComponent(_:_:_:)`](cfurlgetbyterangeforcomponent(______)~3f9b82.md) — Returns the range of the specified component in the bytes of a URL.
- [`CFURLGetTypeID()`](cfurlgettypeid().md) — Returns the type identifier for the `CFURL` opaque type.
- [`CFURLResourceIsReachable(_:_:)`](cfurlresourceisreachable(____)~6491e0.md) — Returns whether the resource pointed to by a file URL can be reached.
