---
title: "init(keyName:)"
path: /documentation/corespotlight/cscustomattributekey/init(keyname:)
url: https://developer.apple.com/documentation/corespotlight/cscustomattributekey/init(keyname:)
kind: init
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# init(keyName:)

*Initializer*

Returns a new custom attribute key with the specified name.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
convenience init?(keyName: String)
```

## Parameters

- `keyName`: The name of the custom attribute for use as a key in a [`CSSearchableItemAttributeSet`](../cssearchableitemattributeset.md). The key name must be a string that contains only ASCII characters and no punctuation other than the underscore (that is “_”). The prefix `kMD` is reserved.

## Return Value

A new custom attribute key.

## Discussion

To create custom attribute key names, use a reverse DNS format that includes your company name and does not include the period character (”.”). For example, a key name of the form `com_mycompany_myapp_mykeyname` works well.

## See Also

### Creating a custom attribute

- [`init(keyName:searchable:searchableByDefault:unique:multiValued:)`](init(keyname_searchable_searchablebydefault_unique_multivalued_)~3b5a06.md) — Returns a new custom attribute key with the specified name and properties.
- [`init(coder:)`](init(coder_)~4dd5ba.md)
