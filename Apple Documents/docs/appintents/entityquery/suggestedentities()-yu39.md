---
title: "suggestedEntities()"
path: /documentation/appintents/entityquery/suggestedentities()-yu39
url: https://developer.apple.com/documentation/appintents/entityquery/suggestedentities()-yu39
kind: method
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# suggestedEntities()

*Instance Method*

Returns the initial results to display when the system presents options backed by this query.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@backDeployed(before: macOS 15.0, iOS 18.0, watchOS 11.0, tvOS 18.0, visionOS 2.0)
func suggestedEntities() async throws -> Self.Result
```
