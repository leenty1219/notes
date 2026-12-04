---
title: "init(containerClassDescription:containerSpecifier:key:index:)"
path: /documentation/foundation/nsindexspecifier/init(containerclassdescription:containerspecifier:key:index:)
url: https://developer.apple.com/documentation/foundation/nsindexspecifier/init(containerclassdescription:containerspecifier:key:index:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(containerClassDescription:containerSpecifier:key:index:)

*Initializer*

Initializes an allocated [`NSIndexSpecifier`](../nsindexspecifier.md) object with a class description, container specifier, collection key, and object index.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(containerClassDescription classDesc: NSScriptClassDescription, containerSpecifier container: NSScriptObjectSpecifier?, key property: String, index: Int)
```

## Parameters

- `classDesc`: Description for the container of the collection.
- `container`: Container of the collection.
- `property`: Name of the collection.
- `index`: The object within the `key` collection the index specifier is to identify.

## Return Value

Initialized [`NSIndexSpecifier`](../nsindexspecifier.md) object with its `index` property set to `objectIndex`.

## Discussion

Invokes the super class’s [`init(containerClassDescription:containerSpecifier:key:)`](../nsscriptobjectspecifier/init(containerclassdescription_containerspecifier_key_)~ea2512.md) method and sets the `index` property of the index specifier to `objectIndex`.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)
