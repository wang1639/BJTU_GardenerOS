.altmacro
.macro SAVE_GP n
    sd x\n, \n*8(sp)
.endm
.macro LOAD_GP n
    ld x\n, \n*8(sp)
.endm
    .section .text.trampoline
    .globl __alltraps
    .globl __restore
    .align 2
__alltraps:
    csrrw sp, sscratch, sp
    # sp现在指向用户空间TrapContext，sscratch保存用户栈
    sd x1, 1*8(sp)
    sd x3, 3*8(sp)
    .set n, 5
    .rept 27
        SAVE_GP %n
        .set n, n+1
    .endr
    csrr t0, sstatus
    csrr t1, sepc
    sd t0, 32*8(sp)
    sd t1, 33*8(sp)
    csrr t2, sscratch
    sd t2, 2*8(sp)

    # 从 TrapContext 读取 kernel_satp / kernel_sp / trap_handler
    ld t0, 34*8(sp)   # kernel_satp
    ld t1, 36*8(sp)   # trap_handler
    ld sp, 35*8(sp)   # 切内核栈

    # 切换到内核页表
    csrw satp, t0
    sfence.vma
    jr t1

__restore:
    # a0: TrapContext 用户虚拟地址； a1: 用户satp令牌
    csrw satp, a1
    sfence.vma
    csrw sscratch, a0
    mv sp, a0

    ld t0, 32*8(sp)
    ld t1, 33*8(sp)
    csrw sstatus, t0
    csrw sepc, t1

    ld x1, 1*8(sp)
    ld x3, 3*8(sp)
    .set n, 5
    .rept 27
        LOAD_GP %n
        .set n, n+1
    .endr
    ld sp, 2*8(sp)
    sret
