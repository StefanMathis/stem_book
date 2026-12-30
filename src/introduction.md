<p align="center">
  <img src="img/generated/stem-book.svg" alt="stem" width="304">
</p>

# Introduction

stem is a **S**imulation **T**oolbox for **E**lectric **M**achines written in
Rust. It provides building blocks for describing electrical machines,
calculating their properties and simulating their operation.

> **Project status (December 2026).** The machine description layer of stem
> is complete and available on crates.io. Its API is documented in the
> individual crates, and Part I of this book is currently under development.
> Publication of the physical modelling and simulation layers is planned for 2027.

## Why stem?

- You have an idea for a new winding. What's its winding factor? What
  spatial harmonics does it produce? You could implement the underlying
  winding theory yourself, but you'd rather spend your time experimenting
  with different layouts. And eventually, you'd like to use the most
  promising ones in a coupled electromagnetic–thermal simulation.
- You want to reduce the slot leakage inductance of your machine without
  sacrificing too much winding area. How should you change the shape of
  the slots?
- You've developed a new analytical model for a surface-mounted permanent-magnet
  machine. You really don't want to write an entire simulation framework just to
  put it to use - isn't there an existing one you can adapt for your problem?
- Or perhaps you just want to generate vector graphics of your motor for a
  publication.

stem is designed to give you all of this or just the parts you need.

You can evaluate a winding without ever needing to think about the magnetic core
holding it. However, if you combine the winding with a core, you can calculate
the slot leakage inductance. Add a second core with surface-mounted magnets, and
you have a complete electrical machine. You can now determine its torque over
speed (S1) characteristic via coupled electromagnetic-thermal simulations or
simply find out how much it weighs.

And why stop there? Perhaps you're wondering whether the rotor will withstand
the centrifugal forces at maximum speed. You can use the same machine
description to supply the geometry and material data to a mechanical FEM solver
which isn't even part of stem.

![From the MEAS-Servo winding to the complete motor: calculate winding factors, resistance and slot leakage, then explore the S1 characteristic or supply geometry and materials to a mechanical FEM solver.](img/generated/meas_servo_workflow.svg)

In short, stem adapts to your workflow rather than the other way around. You
don't need to commit to the framework to benefit from it as a toolbox.

## About this book

This book shows you how to describe, analyse, simulate and optimize electrical
machines using stem. It assumes basic Rust and familiarity with electrical
machines. Like stem itself, the book is organized into three layers:
1. **Machine descriptions**. What does the machine look like? What
   materials is it made of? Which spatial harmonics does the winding create?
   Even without a simulation, we can already determine the mass of the
   rotor or the phase resistance at a given winding temperature.
2. **Physical models**. How much electromagnetic torque does the
   machine produce at a given current? How much heat is generated
   in its windings? Physical models use machine descriptions to
   answer questions like these.
3. **Applications**. How long does a loaded motor take to start?
   What torque can it deliver continuously without overheating?
   Applications use physical models to answer engineering questions
   about the operation of a machine.

Each of the layers is composed of multiple libraries ("crates"),
which can be used on their own or within the framework. This book does not aim
at explaining their individual APIs; each crate is documented to stand on its
own. See the [ecosystem](appendix/ecosystem.md) page for details.

## Let's get started

What do you get when you combine the squirrel cage of an induction
motor with the permanent magnets of a synchronous motor?

In the first chapter, we'll build a description of just such a machine, starting
with its materials and working our way up to the complete motor.
