---
title: "add(key:dependency:)"
path: /documentation/appintents/appdependencymanager/add(key:dependency:)-2le3x
url: https://developer.apple.com/documentation/appintents/appdependencymanager/add(key:dependency:)-2le3x
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# add(key:dependency:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final func add<Dependency>(key: AnyHashable? = nil, dependency dependencyProvider: @autoclosure @escaping @Sendable () -> Dependency) where Dependency : Sendable
```
