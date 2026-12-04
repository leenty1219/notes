---
title: "makeExpression()"
path: /documentation/appintents/intentvalueexpressing/makeexpression()-7eu4s
url: https://developer.apple.com/documentation/appintents/intentvalueexpressing/makeexpression()-7eu4s
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# makeExpression()

*Instance Method*

Creates an intent value expression that represents this value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func makeExpression() -> IntentValueExpression
```

## Return Value

An intent value expression representing this value.

## Discussion

This implementation creates an expression that wraps this value directly, allowing for lazy evaluation during the conversion process.
