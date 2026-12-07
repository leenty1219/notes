---
title: "CFURLDestroyResource(_:_:)"
path: /documentation/corefoundation/cfurldestroyresource(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurldestroyresource(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFURLDestroyResource(_:_:)

*Function*

Destroys a resource indicated by a given URL.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFURLDestroyResource(_ url: CFURL!, _ errorCode: UnsafeMutablePointer<Int32>!) -> Bool
```

## Parameters

- `url`: The `CFURL` object of the resource to destroy.
- `errorCode`: On return, `0` if successful, otherwise an error code indicating the nature of the problem. See [`CFURLError`](cfurlerror.md) for a list of possible error codes.

## Return Value

`true` if successful, `false` otherwise.

## Discussion

If `url` uses an http scheme, an http `DELETE` request is sent to the resource. If `url` uses a file scheme, then:

- if the reference is a file, the file is deleted;
- if the reference is a directory and the directory is empty, the directory is deleted;
- if the reference is a directory and the directory is not empty, the function returns `false` and `errorCode` contains `kCFURLUnknownError`.

## See Also

### Core Foundation URL Access Utilities Miscellaneous Functions

- [`CFURLCreateDataAndPropertiesFromResource(_:_:_:_:_:_:)`](cfurlcreatedataandpropertiesfromresource(____________)~d1f029.md) — Loads the data and properties referred to by a given URL. *(deprecated)*
- [`CFURLCreatePropertyFromResource(_:_:_:_:)`](cfurlcreatepropertyfromresource(________)~6bb034.md) — Returns a given property specified by a given URL and property string. *(deprecated)*
- [`CFURLWriteDataAndPropertiesToResource(_:_:_:_:)`](cfurlwritedataandpropertiestoresource(________)~bfb25b.md) — Writes the given data and properties to a given URL. *(deprecated)*
