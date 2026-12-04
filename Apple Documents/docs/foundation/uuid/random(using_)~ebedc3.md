---
title: "random(using:)"
path: /documentation/foundation/uuid/random(using:)
url: https://developer.apple.com/documentation/foundation/uuid/random(using:)
kind: method
module: Foundation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# random(using:)

*Type Method*

Generates a new random UUID.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
static func random(using generator: inout some RandomNumberGenerator) -> UUID
```

## Parameters

- `generator`: The random number generator to use when creating the new random value.

## Return Value

A random UUID.
