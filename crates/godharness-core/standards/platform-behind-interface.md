---
id: platform-behind-interface
title: Platform-Specific Code Behind an Interface
keywords: [windows, macos, linux, cross-platform, operating system, platform specific]
paths: []
must-read: false
supersedes: []
relates-to: [interface-segregation, dependency-direction]
---

## Rule

Operating-system and platform-specific code sits behind one interface (for example an
`OperatingSystem` trait or class) with one implementation per platform. Callers use the
interface; supporting a new platform is one new implementation.

## Why

Platform checks spread through business logic turn every new platform into a hunt through the
whole codebase, and every untested branch into a bug on the platform nobody ran.

## How to apply

When adding a platform check (`cfg(target_os)`, `process.platform`, `sys.platform`) outside the
platform implementations, move the behavior into the interface instead.
