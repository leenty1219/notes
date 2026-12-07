---
title: "EventModifiers"
path: /documentation/swiftui/eventmodifiers
url: https://developer.apple.com/documentation/swiftui/eventmodifiers
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EventModifiers

*Structure*

A set of key modifiers that you can add to a gesture.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct EventModifiers
```

## Topics

### Getting modifier keys

- [`all`](eventmodifiers/all.md) — All possible modifier keys.
- [`capsLock`](eventmodifiers/capslock.md) — The Caps Lock key.
- [`command`](eventmodifiers/command.md) — The Command key.
- [`control`](eventmodifiers/control.md) — The Control key.
- [`numericPad`](eventmodifiers/numericpad.md) — Any key on the numeric keypad.
- [`option`](eventmodifiers/option.md) — The Option key.
- [`shift`](eventmodifiers/shift.md) — The Shift key.
- [`function`](eventmodifiers/function.md) — The Function key. *(deprecated)*

### Creating a set of options

- [`init(rawValue:)`](eventmodifiers/init(rawvalue_)~856649.md) — Creates a new set from a raw value.
- [`rawValue`](eventmodifiers/rawvalue.md) — The raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating keyboard shortcuts

- [`keyboardShortcut(_:)`](view/keyboardshortcut(__)~c0ff07.md) — Assigns a keyboard shortcut to the modified control.
- [`keyboardShortcut(_:modifiers:)`](view/keyboardshortcut(__modifiers_)~c4683e.md) — Defines a keyboard shortcut and assigns it to the modified control.
- [`keyboardShortcut(_:modifiers:localization:)`](view/keyboardshortcut(__modifiers_localization_)~d745d9.md) — Defines a keyboard shortcut and assigns it to the modified control.
- [`keyboardShortcut`](environmentvalues/keyboardshortcut.md) — The keyboard shortcut that buttons in this environment will be triggered with.
- [`KeyboardShortcut`](keyboardshortcut.md) — Keyboard shortcuts describe combinations of keys on a keyboard that the user can press in order to activate a button or toggle.
- [`KeyEquivalent`](keyequivalent.md) — Key equivalents consist of a letter, punctuation, or function key that can be combined with an optional set of modifier keys to specify a keyboard shortcut.
