---
title: "setPropertyData(address:qualifier:data:)"
path: /documentation/coreaudio/audiohardwareobject/setpropertydata(address:qualifier:data:)-7cfn
url: https://developer.apple.com/documentation/coreaudio/audiohardwareobject/setpropertydata(address:qualifier:data:)-7cfn
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setPropertyData(address:qualifier:data:)

*Instance Method*

Tells an AudioObject to change the value of the given property using the  provided data.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setPropertyData(address: AudioObjectPropertyAddress, qualifier: Data? = nil, data: inout Data) async throws
```

## Parameters

- `address`: An AudioObjectPropertyAddress indicating which property is being changed.
- `qualifier`: A buffer of data to be used in determining the data of the property being set. Note that not all properties require qualification, in which case this value will be nil.
- `data`: A buffer which on entry contains the data to be used to change the property’s value, and on exit contains the property’s value after being set.

## Discussion

The async variation of setPropertyValue does not return until the property has been set.
