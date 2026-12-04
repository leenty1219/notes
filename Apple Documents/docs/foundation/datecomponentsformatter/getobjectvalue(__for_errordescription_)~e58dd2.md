---
title: "getObjectValue(_:for:errorDescription:)"
path: /documentation/foundation/datecomponentsformatter/getobjectvalue(_:for:errordescription:)
url: https://developer.apple.com/documentation/foundation/datecomponentsformatter/getobjectvalue(_:for:errordescription:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getObjectValue(_:for:errorDescription:)

*Instance Method*

`NSDateComponentsFormatter` currently only implements formatting, not parsing. Until it implements parsing, this will always return `NO`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getObjectValue(_ obj: AutoreleasingUnsafeMutablePointer<AnyObject?>?, for string: String, errorDescription error: AutoreleasingUnsafeMutablePointer<NSString?>?) -> Bool
```
