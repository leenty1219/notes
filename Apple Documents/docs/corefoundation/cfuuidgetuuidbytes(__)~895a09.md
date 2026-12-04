---
title: "CFUUIDGetUUIDBytes(_:)"
path: /documentation/corefoundation/cfuuidgetuuidbytes(_:)
url: https://developer.apple.com/documentation/corefoundation/cfuuidgetuuidbytes(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFUUIDGetUUIDBytes(_:)

*Function*

Returns the value of a UUID object as raw bytes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFUUIDGetUUIDBytes(_ uuid: CFUUID!) -> CFUUIDBytes
```

## Parameters

- `uuid`: The CFUUID object to examine.

## Return Value

The value of `uuid` represented as raw bytes.

## See Also

### Getting Information About CFUUID Objects

- [`CFUUIDCreateString(_:_:)`](cfuuidcreatestring(____)~edf6cf.md) — Returns the string representation of a specified CFUUID object.
- [`CFUUIDGetConstantUUIDWithBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cfuuidgetconstantuuidwithbytes(__________________________________)~926f58.md) — Returns a CFUUID object from raw UUID bytes.
