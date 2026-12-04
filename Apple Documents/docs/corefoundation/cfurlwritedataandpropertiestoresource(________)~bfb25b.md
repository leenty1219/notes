---
title: "CFURLWriteDataAndPropertiesToResource(_:_:_:_:)"
path: /documentation/corefoundation/cfurlwritedataandpropertiestoresource(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlwritedataandpropertiestoresource(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFURLWriteDataAndPropertiesToResource(_:_:_:_:)

*Function*

Writes the given data and properties to a given URL.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFURLWriteDataAndPropertiesToResource(_ url: CFURL!, _ dataToWrite: CFData!, _ propertiesToWrite: CFDictionary!, _ errorCode: UnsafeMutablePointer<Int32>!) -> Bool
```

## Parameters

- `url`: The resource to write.
- `dataToWrite`: The data to write. Pass `NULL` to write only properties.
- `propertiesToWrite`: The properties to write. Pass `NULL` to write only data. See [File URL Properties](file-url-properties.md) and [HTTP URL Properties](http-url-properties.md) for the list of available properties.
- `errorCode`: Upon return, `0` if successful, otherwise contains an error code indicating the nature of the problem. See [`CFURLError`](cfurlerror.md) for a list of possible error codes.

## Return Value

`true` if successful, `false` otherwise.

## Discussion

Properties not present in `propertiesToWrite` are left unchanged, hence if `propertiesToWrite` is `NULL` or empty, the URL’s properties are not changed at all.

If `url` uses a file scheme and it references a file, the contents of `dataToWrite` are written to the referenced file, overwriting any preexisting data, and the file’s properties are modified according to `propertiesToWrite`. If the file does not exist, but all intermediate directories along the path do already exist, the file is created (otherwise it is not).

If `url` uses a file scheme and it references a directory (the last path character is “`/`”), the contents of `dataToWrite` are ignored, but if the parameter value is not `NULL`—and all intermediate directories along the path do already exist—a new directory is created  (otherwise it is not).

If `url` uses an http scheme, an http `PUT` request is sent to the resource with `propertiesToWrite` as the header fields and `dataToWrite` as the data.

## See Also

### Core Foundation URL Access Utilities Miscellaneous Functions

- [`CFURLCreateDataAndPropertiesFromResource(_:_:_:_:_:_:)`](cfurlcreatedataandpropertiesfromresource(____________)~d1f029.md) — Loads the data and properties referred to by a given URL. *(deprecated)*
- [`CFURLCreatePropertyFromResource(_:_:_:_:)`](cfurlcreatepropertyfromresource(________)~6bb034.md) — Returns a given property specified by a given URL and property string. *(deprecated)*
- [`CFURLDestroyResource(_:_:)`](cfurldestroyresource(____)~6abb35.md) — Destroys a resource indicated by a given URL. *(deprecated)*
