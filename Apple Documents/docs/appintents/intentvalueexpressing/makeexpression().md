---
title: "makeExpression()"
path: /documentation/appintents/intentvalueexpressing/makeexpression()
url: https://developer.apple.com/documentation/appintents/intentvalueexpressing/makeexpression()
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

This method creates an expression that the system can evaluate later to produce an intent value container.

## Default Implementations

### IntentValueExpressing Implementations

- [`makeExpression()`](makeexpression()-7eu4s.md) — Creates an intent value expression that represents this value.
