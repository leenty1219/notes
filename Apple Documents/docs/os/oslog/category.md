---
title: "OSLog.Category"
path: /documentation/os/oslog/category
url: https://developer.apple.com/documentation/os/oslog/category
kind: struct
module: os
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+"
---

# OSLog.Category

*Structure*

System-defined categories that identify well-known parts of your app.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+

```swift
struct Category
```

## Topics

### Logging Signposts

- [`pointsOfInterest`](category/pointsofinterest.md) — The category you use to log signposts.
- [`dynamicStackTracing`](category/dynamicstacktracing.md) — The category for dynamic stack tracing.
- [`dynamicTracing`](category/dynamictracing.md) — The category for dynamic tracing.

### Inspecting Log Categories

- [`rawValue`](category/rawvalue.md) — A string that uniquely identifies a logging category.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Log

- [`init(subsystem:category:)`](init(subsystem_category_)-17gyy~ccc904.md) — Creates a log using the specified subsystem and category.
- [`init(subsystem:category:)`](init(subsystem_category_)-72ghw~dc717b.md) — Creates a log using the specified subsystem and system-defined category.
