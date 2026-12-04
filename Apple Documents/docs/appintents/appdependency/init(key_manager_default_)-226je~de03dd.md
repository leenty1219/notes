---
title: "init(key:manager:default:)"
path: /documentation/appintents/appdependency/init(key:manager:default:)-226je
url: https://developer.apple.com/documentation/appintents/appdependency/init(key:manager:default:)-226je
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(key:manager:default:)

*Initializer*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init(key: AnyHashable? = nil, manager: AppDependencyManager = .shared, default defaultValueProvider: @escaping () async throws -> Value)
```
