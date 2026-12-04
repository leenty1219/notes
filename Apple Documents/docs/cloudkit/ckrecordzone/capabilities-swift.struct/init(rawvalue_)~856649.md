---
title: "init(rawValue:)"
path: /documentation/cloudkit/ckrecordzone/capabilities-swift.struct/init(rawvalue:)
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/capabilities-swift.struct/init(rawvalue:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init(rawValue:)

*Initializer*

Creates a set of capabilities for a record zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init(rawValue: UInt)
```

## Parameters

- `rawValue`: An integer that represents the combined set of capabilities to create.

## Discussion

Capabilities on record zones that you create locally aren’t valid until you save the record zone. Capabilities on record zones that you fetch from the server are always valid.
