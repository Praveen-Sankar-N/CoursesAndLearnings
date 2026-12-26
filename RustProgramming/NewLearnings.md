# A. Stack and Working of Stack Pointer and Base Pointer

## 1. Core Concepts

On 32-bit x86 architectures, the stack grows downward: each push
decreases the stack address.

- **ESP (Extended Stack Pointer)** points to the current top of the
  stack. ESP changes during `PUSH`, `POP`, `CALL`, `RET`, and stack
  allocation or deallocation.
- **EBP (Extended Base Pointer)** is the base pointer for the active
  function. It remains fixed while the function executes, providing
  stable offsets for arguments and local variables.

## 2. Example C Program

```c
int add(int a, int b) {
    int sum = a + b;
    printf("%d\n", sum);
    return sum;
}

int main(void) {
    int res = add(5, 10);
    return 0;
}
```

Initial assumptions:

- Calling convention: `cdecl`
- `main` base pointer: `EBP = 0x1000`
- `main` stack pointer: `ESP = 0x0FF0`

## 3. Stack Memory Layout Inside `add`

After `add` executes its prologue, its stack frame is based around
`EBP = 0x0FE0`.

| Address range | EBP offset | Contents | Notes |
| --- | --- | --- | --- |
| `0x0FEC-0x0FEF` | `[ebp + 12]` | `10` | Second argument, `b` |
| `0x0FE8-0x0FEB` | `[ebp + 8]` | `5` | First argument, `a` |
| `0x0FE4-0x0FE7` | `[ebp + 4]` | Return address | Pushed by `CALL` |
| `0x0FE0-0x0FE3` | `[ebp + 0]` | Saved EBP: `0x1000` | Base pointer of `main` |
| `0x0FDC-0x0FDF` | `[ebp - 4]` | Local variable `sum` | Allocated by `sub esp, 4` |

## 4. Register and Assembly Execution

### Phase 1: Caller Setup in `main`

The arguments are pushed from right to left. `CALL` then pushes the
return address and transfers control to `add`.

```asm
push 10          ; ESP: 0x0FF0 -> 0x0FEC
push 5           ; ESP: 0x0FEC -> 0x0FE8
call add         ; ESP: 0x0FE8 -> 0x0FE4
```

At this point:

- `EBP = 0x1000`
- `ESP = 0x0FE4`

### Phase 2: Function Prologue in `add`

`add` saves `main`'s base pointer, establishes its own base pointer,
and reserves space for its local variables.

```asm
push ebp         ; ESP: 0x0FE4 -> 0x0FE0
mov ebp, esp     ; EBP: 0x1000 -> 0x0FE0
sub esp, 4       ; ESP: 0x0FE0 -> 0x0FDC
```

At this point:

- `EBP = 0x0FE0`
- `ESP = 0x0FDC`

### Phase 3: Function Body in `add`

During normal statements, ESP and EBP do not move because the local
variable space was reserved in the prologue.

```asm
mov eax, [ebp + 8]    ; Load a (5)
add eax, [ebp + 12]   ; Add b (10); EAX = 15
mov [ebp - 4], eax    ; Store 15 in sum
```

Before calling `printf`, ESP temporarily moves down to pass arguments.
It returns to its previous position after `printf` returns and the
caller cleans up the arguments.

```asm
push dword [ebp - 4]  ; ESP: 0x0FDC -> 0x0FD8
push fmt_string       ; ESP: 0x0FD8 -> 0x0FD4
call printf           ; ESP moves lower inside printf
add esp, 8            ; ESP: 0x0FD4 -> 0x0FDC
```

EBP remains fixed at `0x0FE0`, allowing `add` to continue locating its
variables with stable offsets.

### Phase 4: Epilogue and Return from `add`

The return value is placed in EAX, the local variable space is
deallocated, and control returns to `main`.

```asm
mov eax, [ebp - 4]    ; EAX = 15
mov esp, ebp          ; ESP: 0x0FDC -> 0x0FE0
pop ebp               ; EBP = 0x1000; ESP = 0x0FE4
ret                   ; ESP = 0x0FE8
```

At this point:

- `EAX = 15`
- `EBP = 0x1000`
- `ESP = 0x0FE8`

### Phase 5: Caller Cleanup in `main`

Under `cdecl`, `main` removes the arguments it pushed. The return value
is still stored in EAX.

```asm
add esp, 8            ; ESP: 0x0FE8 -> 0x0FF0
mov [ebp - 4], eax    ; Store 15 in res
```

The caller has been restored to its original state:

- `EBP = 0x1000`
- `ESP = 0x0FF0`

## 5. Key Takeaways

1. **Arguments and the return address are above EBP.**  
   `mov esp, ebp` deallocates the local-variable area below EBP. The
   saved EBP remains at `[ebp]`, and the return address remains at
   `[ebp + 4]`, allowing the epilogue to restore EBP and return safely.

2. **ESP remains fixed during normal statements.**  
   The compiler reserves all required local-variable memory once in the
   prologue with `sub esp, N`. ESP changes later for nested function
   calls or dynamic stack allocation.
