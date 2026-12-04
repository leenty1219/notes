---
title: "CFURLGetByteRangeForComponent(_:_:_:)"
path: /documentation/corefoundation/cfurlgetbyterangeforcomponent(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlgetbyterangeforcomponent(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLGetByteRangeForComponent(_:_:_:)

*Function*

Returns the range of the specified component in the bytes of a URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLGetByteRangeForComponent(_ url: CFURL!, _ component: CFURLComponentType, _ rangeIncludingSeparators: UnsafeMutablePointer<CFRange>!) -> CFRange
```

## Parameters

- `url`: The URL containing `component`.
- `component`: The type of component in `anURL` whose range you want to obtain. See [`CFURLComponentType`](cfurlcomponenttype.md) for possible values.
- `rangeIncludingSeparators`: Specifies the range of `component` including the sequences that separate component from the previous and next components. If there is no previous or next components, this function will match the range of the component itself. If `anURL` does not contain `component`, `rangeIncludingSeparators` is set to the location where the component would be inserted.

## Return Value

The range of bytes for `component` in the buffer returned by the [`CFURLGetBytes(_:_:_:)`](cfurlgetbytes(______)~d56dc4.md) function. If `anURL` does not contain `component`, the first part of the returned range is set to [`kCFNotFound`](kcfnotfound.md).

## Discussion

This function is intended to be used in conjunction with the [`CFURLGetBytes(_:_:_:)`](cfurlgetbytes(______)~d56dc4.md) function, since the range returned is only applicable to the bytes returned by [`CFURLGetBytes(_:_:_:)`](cfurlgetbytes(______)~d56dc4.md).

## See Also

### Getting URL Properties

- [`CFURLGetBaseURL(_:)`](cfurlgetbaseurl(__)~f57e30.md) — Returns the base URL of a given URL if it exists.
- [`CFURLGetBytes(_:_:_:)`](cfurlgetbytes(______)~d56dc4.md) — Returns by reference the byte representation of a URL object.
- [`CFURLGetTypeID()`](cfurlgettypeid().md) — Returns the type identifier for the `CFURL` opaque type.
- [`CFURLResourceIsReachable(_:_:)`](cfurlresourceisreachable(____)~6491e0.md) — Returns whether the resource pointed to by a file URL can be reached.
