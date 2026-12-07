---
title: "buildEither(second:)"
path: /documentation/swiftui/compositorcontentbuilder/buildeither(second:)
url: https://developer.apple.com/documentation/swiftui/compositorcontentbuilder/buildeither(second:)
kind: method
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# buildEither(second:)

*Type Method*

Produces content for a conditional statement in a multi-statement closure when the condition is false.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
@export(implementation) static func buildEither<F>(second: F) -> _ConditionalContent<_LimitedAvailabilityCompositorContent, F> where F : CompositorContent
```

## Discussion

Conditional statements in a [`CompositorContentBuilder`](../compositorcontentbuilder.md) must contain both an `if` statement and an `else` statement, and the condition can only perform a compiler check for availability, like in the following code:

```swift
var body: some CompositorContent {
    if #available(visionOS 100, *) {
        MyNewContent()
    } else {
        MyOldContent()
    }
}
```
