---
title: "parse(_:)"
path: /documentation/foundation/url/parsestrategy/parse(_:)
url: https://developer.apple.com/documentation/foundation/url/parsestrategy/parse(_:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# parse(_:)

*Instance Method*

Parses a URL string in accordance with this strategy and returns the parsed value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func parse(_ value: String) throws -> URL
```

## Parameters

- `value`: The string to parse.

## Return Value

The parsed integer value.

## Discussion

Use this method to repeatedly parse integer strings with the same [`URL.ParseStrategy`](../parsestrategy.md). To parse a single integer string, use the URL initializer [`init(_:strategy:)`](../init(__strategy_)~7ee167.md).

This method throws an error if the parse strategy can’t parse the provided string.
