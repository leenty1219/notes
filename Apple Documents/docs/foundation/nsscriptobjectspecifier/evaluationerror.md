---
title: "evaluationError"
path: /documentation/foundation/nsscriptobjectspecifier/evaluationerror
url: https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier/evaluationerror
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# evaluationError

*Instance Property*

Returns the object specifier in which an evaluation error occurred.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var evaluationError: NSScriptObjectSpecifier? { get }
```

## Return Value

The object specifier in which an evaluation error occurred.

## Discussion

The object specifier failing to evaluate could be the receiver or any container specifier “above” the receiver.

## See Also

### Getting evaluation errors

- [`evaluationErrorNumber`](evaluationerrornumber.md) — Sets the value of the evaluation error.
