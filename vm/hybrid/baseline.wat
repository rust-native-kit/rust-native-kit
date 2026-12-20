(module
  ;; The middle call is deliberately surrounded by work in the caller.
  (func $step (export "step") (param i32) (result i32)
    local.get 0 i32.const 3 i32.mul i32.const 1 i32.add)
  (func $score (export "score") (param i32) (result i32)
    local.get 0 i32.const 7 i32.add
    call $step
    i32.const 2 i32.mul)

  ;; Evaluate a polynomial with wrapping arithmetic.
  (func (export "curve") (param i64) (result i64)
    local.get 0 i64.const 13 i64.mul i64.const 4 i64.add
    local.get 0 i64.mul i64.const 11 i64.sub
    local.get 0 i64.mul i64.const 31 i64.add
    local.get 0 i64.mul i64.const 5 i64.sub
    local.get 0 i64.mul i64.const 23 i64.add)

  ;; A tiny screen. The page and its command are one little-endian u32
  ;; at address 0. A saved page is copied there before the first render.
  (memory (export "memory") 1)
  (func (export "prepare_state") (param i32) (result i32) i32.const 0)
  (func (export "save_state") (result i64) i64.const 17179869184)
  (func (export "run_event") (param i64) (result i64)
    local.get 0 i64.const 0 i64.ne
    if
      i32.const 0 i32.const 0 i32.load call $score i32.store
    end
    i64.const 17179869184))
