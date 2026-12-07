---
title: "init(promptLabel:usesIndexedCollation:items:)"
path: /documentation/appintents/intentitemcollection/init(promptlabel:usesindexedcollation:items:)
url: https://developer.apple.com/documentation/appintents/intentitemcollection/init(promptlabel:usesindexedcollation:items:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(promptLabel:usesIndexedCollation:items:)

*Initializer*

Create a `ItemCollection` containing `Items`, or one or more `Sections`.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(promptLabel: LocalizedStringResource? = nil, usesIndexedCollation: Bool = false, items: [Result]) where Result : DisplayRepresentable
```
