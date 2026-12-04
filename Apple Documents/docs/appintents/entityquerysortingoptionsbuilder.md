---
title: "EntityQuerySortingOptionsBuilder"
path: /documentation/appintents/entityquerysortingoptionsbuilder
url: https://developer.apple.com/documentation/appintents/entityquerysortingoptionsbuilder
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQuerySortingOptionsBuilder

*Enumeration*

A result builder that allows you to declaratively describe the sorting options for an entity query.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder enum EntityQuerySortingOptionsBuilder<Entity> where Entity : AppEntity
```

## Topics

### Building sorting options

- [`buildBlock(_:)`](entityquerysortingoptionsbuilder/buildblock(__)~3ad7cd.md)

### Type Methods

- [`buildExpression(_:)`](entityquerysortingoptionsbuilder/buildexpression(__)~e4634c.md)

## See Also

### Creating the sorting options

- [`init(content:)`](entityquerysortingoptions/init(content_)~f6279a.md)
