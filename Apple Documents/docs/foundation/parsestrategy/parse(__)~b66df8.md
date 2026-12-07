---
title: "parse(_:)"
path: /documentation/foundation/parsestrategy/parse(_:)
url: https://developer.apple.com/documentation/foundation/parsestrategy/parse(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# parse(_:)

*Instance Method*

Parses a value, using this strategy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func parse(_ value: Self.ParseInput) throws -> Self.ParseOutput
```

## Parameters

- `value`: A value whose type matches the strategy’s [`ParseInput`](parseinput.md) type.

## Return Value

A parsed value of the type declared by [`ParseOutput`](parseoutput.md).

## Discussion

This method throws an error if the parse strategy can’t parse `value`.
