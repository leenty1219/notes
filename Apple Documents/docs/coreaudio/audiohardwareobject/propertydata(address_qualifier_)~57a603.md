---
title: "propertyData(address:qualifier:)"
path: /documentation/coreaudio/audiohardwareobject/propertydata(address:qualifier:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwareobject/propertydata(address:qualifier:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# propertyData(address:qualifier:)

*Instance Method*

Queries an AudioHardwareObject to get the data of the given property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func propertyData(address: AudioObjectPropertyAddress, qualifier: Data? = nil) throws -> Data
```

## Parameters

- `address`: An AudioObjectPropertyAddress indicating which property is being queried.
- `qualifier`: A buffer of data to be used in determining the data of the property being queried. Note that not all properties require qualification, in which case this value will be nil.

## Return Value

A buffer containing the data for the given property
