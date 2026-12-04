---
title: "init(promptLabel:usesIndexedCollation:sectionsBuilder:)"
path: /documentation/appintents/intentitemcollection/init(promptlabel:usesindexedcollation:sectionsbuilder:)
url: https://developer.apple.com/documentation/appintents/intentitemcollection/init(promptlabel:usesindexedcollation:sectionsbuilder:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(promptLabel:usesIndexedCollation:sectionsBuilder:)

*Initializer*

Create an `ItemCollection` containing `Items`, or one or more `Sections` provided by a builder.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(promptLabel: LocalizedStringResource? = nil, usesIndexedCollation: Bool = false, @IntentItemSection<Result>.Builder sectionsBuilder: () -> [IntentItemSection<Result>])
```
