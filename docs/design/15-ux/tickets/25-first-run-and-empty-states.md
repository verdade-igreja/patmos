# 25 The first five minutes

Status: open
Priority: P1
Size: M
Blocked by: 05, 21
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

A new install opens on "Nada aberto · Clique em um item do roteiro", with no items to click. Nothing says what to do first. Empty areas state a fact without a way out: "Nenhuma imagem nesta playlist." has no button beside it. "Nenhum item no roteiro." is the same.

## What

- With an empty library and run order, the centre shows three steps, each with one button and a tick when done: **1 Tela da igreja** (the screen found, and the test picture), **2 Músicas** (colar uma letra, or importar uma pasta), **3 Primeiro roteiro**. It goes away by itself when the third is done, or with "Pular".
- Emet, when set up, does steps 2 and 3 at once: a quiet link under them.
- Every empty state gets one action: Fundos "Importar…", the run order "Adicionar música", Slides "Novo deck", a search with no result "Criar "<texto>"" on Músicas.

## Done when

- A test walks from an empty data folder to a slide on the wall using only what the screen offers.
- An existing library never sees the steps.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
