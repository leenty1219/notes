---
title: "keyWithLocalID(_:)"
path: /documentation/coremedia/cmformatdescription/keywithlocalid(_:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/keywithlocalid(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# keyWithLocalID(_:)

*Instance Method*

Returns the metadata for the local identifier you specify.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func keyWithLocalID(_ localKeyID: OSType) -> [String : CFPropertyList]?
```

## Parameters

- `localKeyID`: The local identifier that represents the key you associate with the metadata description.
