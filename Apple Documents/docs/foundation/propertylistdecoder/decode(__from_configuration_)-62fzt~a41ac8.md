---
title: "decode(_:from:configuration:)"
path: /documentation/foundation/propertylistdecoder/decode(_:from:configuration:)-62fzt
url: https://developer.apple.com/documentation/foundation/propertylistdecoder/decode(_:from:configuration:)-62fzt
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# decode(_:from:configuration:)

*Instance Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func decode<T>(_ type: T.Type, from data: Data, configuration: T.DecodingConfiguration) throws -> T where T : DecodableWithConfiguration
```
