---
title: "CommandsBuilder"
path: /documentation/swiftui/commandsbuilder
url: https://developer.apple.com/documentation/swiftui/commandsbuilder
kind: struct
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# CommandsBuilder

*Structure*

Constructs command sets from multi-expression closures. Like `ContentBuilder`, it supports up to ten expressions in the closure body.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
@resultBuilder struct CommandsBuilder
```

## Topics

### Building content

- [`buildBlock()`](commandsbuilder/buildblock().md) — Builds an empty command set from a block containing no statements.
- [`buildBlock(_:)`](commandsbuilder/buildblock(__)~3ad7cd.md) — Passes a single command group written as a child group through modified.
- [`buildBlock(_:_:)`](commandsbuilder/buildblock(____)~266e03.md)
- [`buildBlock(_:_:_:)`](commandsbuilder/buildblock(______)~4e28c0.md)
- [`buildBlock(_:_:_:_:)`](commandsbuilder/buildblock(________)~a00974.md)
- [`buildBlock(_:_:_:_:_:)`](commandsbuilder/buildblock(__________)~e7c746.md)
- [`buildBlock(_:_:_:_:_:_:)`](commandsbuilder/buildblock(____________)~499789.md)
- [`buildBlock(_:_:_:_:_:_:_:)`](commandsbuilder/buildblock(______________)~c8ee34.md)
- [`buildBlock(_:_:_:_:_:_:_:_:)`](commandsbuilder/buildblock(________________)~0f5316.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:)`](commandsbuilder/buildblock(__________________)~6038ef.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:)`](commandsbuilder/buildblock(____________________)~d8113f.md)

### Building conditionally

- [`buildEither(first:)`](commandsbuilder/buildeither(first_)~ccb979.md) — Produces content for a conditional statement in a multi-statement closure when the condition is true.
- [`buildEither(second:)`](commandsbuilder/buildeither(second_)~3dd8df.md) — Produces content for a conditional statement in a multi-statement closure when the condition is false.
- [`buildIf(_:)`](commandsbuilder/buildif(__)~8a6c2e.md) — Produces an optional widget for conditional statements in multi-statement closures that’s only visible when the condition evaluates to true.
- [`buildLimitedAvailability(_:)`](commandsbuilder/buildlimitedavailability(__)~d61a01.md) — Processes commands for a conditional compiler-control statement that performs an availability check.
- [`buildExpression(_:)`](commandsbuilder/buildexpression(__)~e4634c.md) — Builds an expression within the builder.

## See Also

### Defining commands

- [`commands(content:)`](scene/commands(content_)~0fd3ab.md) — Adds commands to the scene.
- [`commandsRemoved()`](scene/commandsremoved().md) — Removes all commands defined by the modified scene.
- [`commandsReplaced(content:)`](scene/commandsreplaced(content_)~68b361.md) — Replaces all commands defined by the modified scene with the commands from the builder.
- [`Commands`](commands.md) — Conforming types represent a group of related commands that can be exposed to the user via the main menu on macOS and key commands on iOS.
- [`CommandMenu`](commandmenu.md) — Command menus are stand-alone, top-level containers for controls that perform related, app-specific commands.
- [`CommandGroup`](commandgroup.md) — Groups of controls that you can add to existing command menus.
- [`CommandGroupPlacement`](commandgroupplacement.md) — The standard locations that you can place new command groups relative to.
