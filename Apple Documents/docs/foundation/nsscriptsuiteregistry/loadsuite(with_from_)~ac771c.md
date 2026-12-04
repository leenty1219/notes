---
title: "loadSuite(with:from:)"
path: /documentation/foundation/nsscriptsuiteregistry/loadsuite(with:from:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/loadsuite(with:from:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# loadSuite(with:from:)

*Instance Method*

Loads the suite definition encapsulated in `dictionary`; previously, this suite definition was parsed from a `.scriptSuite` property list contained in a framework or in `bundle`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func loadSuite(with suiteDeclaration: [AnyHashable : Any], from bundle: Bundle)
```

## Discussion

The method extracts information from the dictionary and caches it in various internal collection objects. If keys are missing or values are of the wrong type, it logs messages to the console. It also registers class descriptions and command descriptions. In registering a class description, it invokes the [`NSClassDescription`](../nsclassdescription.md) class method [`register(_:for:)`](../nsclassdescription/register(__for_)~3bb660.md). In registering a command description, it arranges for the Apple event translator to handle incoming Apple events that represent the defined commands.

This method is invoked when the shared instance is initialized and when bundles are loaded at runtime. Prior to invoking it, `NSScriptSuiteRegistry` creates the dictionary argument from the `.scriptSuite` property list. If you invoke this method in your code, you should try to do it before the application receives its first Apple event.

## See Also

### Related Documentation

- [`register(_:)`](register(__)-9aplw~ea696b.md) — Registers class description `classDescription` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the class name.
- [`shared()`](shared().md) — Returns the single, shared instance of `NSScriptSuiteRegistry`, creating it first if it doesn’t exist.
- [`register(_:)`](register(__)-5mq91~fe1a7e.md) — Registers command description `commandDesc` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the command name.

### Loading Suites

- [`loadSuites(from:)`](loadsuites(from_)~497768.md) — Loads the suite definitions in bundle `aBundle`, invoking [`loadSuite(with:from:)`](loadsuite(with_from_)~ac771c.md) for each suite found.
