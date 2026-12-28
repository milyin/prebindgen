time

00000000000019f0 <repeated>:
    19f0:	f3 0f 1e fa          	endbr64
    19f4:	48 85 c9             	test   %rcx,%rcx
    19f7:	74 77                	je     1a70 <repeated+0x80>
    19f9:	41 55                	push   %r13
    19fb:	49 89 fd             	mov    %rdi,%r13
    19fe:	41 54                	push   %r12
    1a00:	49 89 cc             	mov    %rcx,%r12
    1a03:	55                   	push   %rbp
    1a04:	48 89 f5             	mov    %rsi,%rbp
    1a07:	53                   	push   %rbx
    1a08:	31 db                	xor    %ebx,%ebx
    1a0a:	48 83 ec 08          	sub    $0x8,%rsp
    1a0e:	84 d2                	test   %dl,%dl
    1a10:	75 2e                	jne    1a40 <repeated+0x50>
    1a12:	0f 1f 00             	nopl   (%rax)
    1a15:	66 66 2e 0f 1f 84 00 00 00 00 00 	data16 cs nopw 0x0(%rax,%rax,1)
    1a20:	48 83 c3 01          	add    $0x1,%rbx
    1a24:	48 89 ee             	mov    %rbp,%rsi
    1a27:	4c 89 ef             	mov    %r13,%rdi
    1a2a:	ff 15 90 35 00 00    	call   *0x3590(%rip)        # 4fc0 <storage_put_by_take>
    1a30:	49 39 dc             	cmp    %rbx,%r12
    1a33:	75 eb                	jne    1a20 <repeated+0x30>
    1a35:	48 83 c4 08          	add    $0x8,%rsp
    1a39:	5b                   	pop    %rbx
    1a3a:	5d                   	pop    %rbp
    1a3b:	41 5c                	pop    %r12
    1a3d:	41 5d                	pop    %r13
    1a3f:	c3                   	ret
    1a40:	48 8d 3d 21 18 00 00 	lea    0x1821(%rip),%rdi        # 3268 <text>
    1a47:	48 83 c3 01          	add    $0x1,%rbx
    1a4b:	ff 15 3f 35 00 00    	call   *0x353f(%rip)        # 4f90 <string_new>
    1a51:	48 89 ee             	mov    %rbp,%rsi
    1a54:	4c 89 ef             	mov    %r13,%rdi
    1a57:	48 89 45 20          	mov    %rax,0x20(%rbp)
    1a5b:	ff 15 5f 35 00 00    	call   *0x355f(%rip)        # 4fc0 <storage_put_by_take>
    1a61:	49 39 dc             	cmp    %rbx,%r12
    1a64:	75 da                	jne    1a40 <repeated+0x50>
    1a66:	eb cd                	jmp    1a35 <repeated+0x45>
    1a68:	0f 1f 84 00 00 00 00 00 	nopl   0x0(%rax,%rax,1)
    1a70:	c3                   	ret

0000000000001a80 <fresh>:
    1a80:	f3 0f 1e fa          	endbr64
    1a84:	41 56                	push   %r14
    1a86:	41 55                	push   %r13
    1a88:	41 54                	push   %r12
    1a8a:	55                   	push   %rbp
    1a8b:	53                   	push   %rbx
    1a8c:	48 83 ec 30          	sub    $0x30,%rsp
    1a90:	64 48 8b 04 25 28 00 00 00 	mov    %fs:0x28,%rax
    1a99:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
    1a9e:	31 c0                	xor    %eax,%eax
    1aa0:	48 85 c9             	test   %rcx,%rcx
    1aa3:	74 64                	je     1b09 <fresh+0x89>
    1aa5:	49 89 fc             	mov    %rdi,%r12
    1aa8:	48 89 cd             	mov    %rcx,%rbp
    1aab:	31 db                	xor    %ebx,%ebx
    1aad:	49 be 00 00 00 00 00 00 0c 40 	movabs $0x400c000000000000,%r14
    1ab7:	84 d2                	test   %dl,%dl
    1ab9:	75 75                	jne    1b30 <fresh+0xb0>
    1abb:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
    1ac0:	48 c7 04 24 2a 00 00 00 	movq   $0x2a,(%rsp)
    1ac8:	48 89 e6             	mov    %rsp,%rsi
    1acb:	4c 89 e7             	mov    %r12,%rdi
    1ace:	48 c7 44 24 08 07 00 00 00 	movq   $0x7,0x8(%rsp)
    1ad7:	4c 89 74 24 10       	mov    %r14,0x10(%rsp)
    1adc:	48 c7 44 24 18 01 00 00 00 	movq   $0x1,0x18(%rsp)
    1ae5:	48 c7 44 24 20 00 00 00 00 	movq   $0x0,0x20(%rsp)
    1aee:	ff 15 cc 34 00 00    	call   *0x34cc(%rip)        # 4fc0 <storage_put_by_take>
    1af4:	48 83 7c 24 20 00    	cmpq   $0x0,0x20(%rsp)
    1afa:	0f 85 40 f5 ff ff    	jne    1040 <fresh.cold>
    1b00:	48 83 c3 01          	add    $0x1,%rbx
    1b04:	48 39 dd             	cmp    %rbx,%rbp
    1b07:	75 b7                	jne    1ac0 <fresh+0x40>
    1b09:	48 8b 44 24 28       	mov    0x28(%rsp),%rax
    1b0e:	64 48 2b 04 25 28 00 00 00 	sub    %fs:0x28,%rax
    1b17:	75 6b                	jne    1b84 <fresh+0x104>
    1b19:	48 83 c4 30          	add    $0x30,%rsp
    1b1d:	5b                   	pop    %rbx
    1b1e:	5d                   	pop    %rbp
    1b1f:	41 5c                	pop    %r12
    1b21:	41 5d                	pop    %r13
    1b23:	41 5e                	pop    %r14
    1b25:	c3                   	ret
    1b26:	66 2e 0f 1f 84 00 00 00 00 00 	cs nopw 0x0(%rax,%rax,1)
    1b30:	48 8d 3d 31 17 00 00 	lea    0x1731(%rip),%rdi        # 3268 <text>
    1b37:	ff 15 53 34 00 00    	call   *0x3453(%rip)        # 4f90 <string_new>
    1b3d:	4c 89 74 24 10       	mov    %r14,0x10(%rsp)
    1b42:	48 89 e6             	mov    %rsp,%rsi
    1b45:	4c 89 e7             	mov    %r12,%rdi
    1b48:	48 c7 04 24 2a 00 00 00 	movq   $0x2a,(%rsp)
    1b50:	48 c7 44 24 08 07 00 00 00 	movq   $0x7,0x8(%rsp)
    1b59:	48 c7 44 24 18 01 00 00 00 	movq   $0x1,0x18(%rsp)
    1b62:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
    1b67:	ff 15 53 34 00 00    	call   *0x3453(%rip)        # 4fc0 <storage_put_by_take>
    1b6d:	48 83 7c 24 20 00    	cmpq   $0x0,0x20(%rsp)
    1b73:	0f 85 c7 f4 ff ff    	jne    1040 <fresh.cold>
    1b79:	48 83 c3 01          	add    $0x1,%rbx
    1b7d:	48 39 dd             	cmp    %rbx,%rbp
    1b80:	75 ae                	jne    1b30 <fresh+0xb0>
    1b82:	eb 85                	jmp    1b09 <fresh+0x89>
    1b84:	ff 15 16 34 00 00    	call   *0x3416(%rip)        # 4fa0 <__stack_chk_fail@GLIBC_2.4>

libperftest_c.so

0000000000009ba0 <storage_put_by_take>:
    9ba0:	53                   	push   %rbx
    9ba1:	48 83 ec 60          	sub    $0x60,%rsp
    9ba5:	48 85 ff             	test   %rdi,%rdi
    9ba8:	74 76                	je     9c20 <storage_put_by_take+0x80>
    9baa:	48 85 f6             	test   %rsi,%rsi
    9bad:	0f 84 e6 00 00 00    	je     9c99 <storage_put_by_take+0xf9>
    9bb3:	48 8b 0e             	mov    (%rsi),%rcx
    9bb6:	48 8b 46 08          	mov    0x8(%rsi),%rax
    9bba:	48 8b 56 10          	mov    0x10(%rsi),%rdx
    9bbe:	44 0f b6 46 18       	movzbl 0x18(%rsi),%r8d
    9bc3:	4c 8b 4e 20          	mov    0x20(%rsi),%r9
    9bc7:	4c 89 4c 24 2f       	mov    %r9,0x2f(%rsp)
    9bcc:	4c 8b 4e 19          	mov    0x19(%rsi),%r9
    9bd0:	4c 89 4c 24 28       	mov    %r9,0x28(%rsp)
    9bd5:	48 c7 46 20 00 00 00 00 	movq   $0x0,0x20(%rsi)
    9bdd:	41 80 f8 02          	cmp    $0x2,%r8b
    9be1:	0f 84 07 01 00 00    	je     9cee <storage_put_by_take+0x14e>
    9be7:	48 89 4c 24 38       	mov    %rcx,0x38(%rsp)
    9bec:	48 89 44 24 40       	mov    %rax,0x40(%rsp)
    9bf1:	48 89 54 24 48       	mov    %rdx,0x48(%rsp)
    9bf6:	44 88 44 24 50       	mov    %r8b,0x50(%rsp)
    9bfb:	48 8b 44 24 28       	mov    0x28(%rsp),%rax
    9c00:	48 8b 4c 24 2f       	mov    0x2f(%rsp),%rcx
    9c05:	48 89 44 24 51       	mov    %rax,0x51(%rsp)
    9c0a:	48 89 4c 24 58       	mov    %rcx,0x58(%rsp)
    9c0f:	48 8d 74 24 38       	lea    0x38(%rsp),%rsi
    9c14:	ff 15 ee c2 04 00    	call   *0x4c2ee(%rip)        # 55f08 <_GLOBAL_OFFSET_TABLE_+0x728>
    9c1a:	48 83 c4 60          	add    $0x60,%rsp
    9c1e:	5b                   	pop    %rbx
    9c1f:	c3                   	ret
    9c20:	ff 15 42 c2 04 00    	call   *0x4c242(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    9c26:	bb 14 00 00 00       	mov    $0x14,%ebx
    9c2b:	bf 14 00 00 00       	mov    $0x14,%edi
    9c30:	be 01 00 00 00       	mov    $0x1,%esi
    9c35:	ff 15 35 c2 04 00    	call   *0x4c235(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    9c3b:	48 85 c0             	test   %rax,%rax
    9c3e:	74 79                	je     9cb9 <storage_put_by_take+0x119>
    9c40:	0f 10 05 43 a4 03 00 	movups 0x3a443(%rip),%xmm0        # 4408a <_fini+0x6ee>
    9c47:	0f 11 00             	movups %xmm0,(%rax)
    9c4a:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
    9c51:	48 c7 44 24 10 14 00 00 00 	movq   $0x14,0x10(%rsp)
    9c5a:	48 89 44 24 18       	mov    %rax,0x18(%rsp)
    9c5f:	48 c7 44 24 20 14 00 00 00 	movq   $0x14,0x20(%rsp)
    9c68:	48 8d 5c 24 10       	lea    0x10(%rsp),%rbx
    9c6d:	48 89 1c 24          	mov    %rbx,(%rsp)
    9c71:	48 8d 05 08 f0 ff ff 	lea    -0xff8(%rip),%rax        # 8c80 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
    9c78:	48 89 44 24 08       	mov    %rax,0x8(%rsp)
    9c7d:	48 8d 3d c3 b1 03 00 	lea    0x3b1c3(%rip),%rdi        # 44e47 <anon.d98d5db9594a13d3af44af3bb7bfd0a9.81.llvm.14599618763864219946>
    9c84:	48 8d 15 ed a1 04 00 	lea    0x4a1ed(%rip),%rdx        # 53e78 <__do_global_dtors_aux_fini_array_entry+0x1d0>
    9c8b:	48 89 e6             	mov    %rsp,%rsi
    9c8e:	ff 15 f4 c1 04 00    	call   *0x4c1f4(%rip)        # 55e88 <_GLOBAL_OFFSET_TABLE_+0x6a8>
    9c94:	e9 90 00 00 00       	jmp    9d29 <storage_put_by_take+0x189>
    9c99:	ff 15 c9 c1 04 00    	call   *0x4c1c9(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    9c9f:	bb 22 00 00 00       	mov    $0x22,%ebx
    9ca4:	bf 22 00 00 00       	mov    $0x22,%edi
    9ca9:	be 01 00 00 00       	mov    $0x1,%esi
    9cae:	ff 15 bc c1 04 00    	call   *0x4c1bc(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    9cb4:	48 85 c0             	test   %rax,%rax
    9cb7:	75 10                	jne    9cc9 <storage_put_by_take+0x129>
    9cb9:	bf 01 00 00 00       	mov    $0x1,%edi
    9cbe:	48 89 de             	mov    %rbx,%rsi
    9cc1:	ff 15 49 bf 04 00    	call   *0x4bf49(%rip)        # 55c10 <_GLOBAL_OFFSET_TABLE_+0x430>
    9cc7:	eb 60                	jmp    9d29 <storage_put_by_take+0x189>
    9cc9:	0f 10 05 81 a3 03 00 	movups 0x3a381(%rip),%xmm0        # 44051 <_fini+0x6b5>
    9cd0:	0f 11 40 10          	movups %xmm0,0x10(%rax)
    9cd4:	0f 10 05 66 a3 03 00 	movups 0x3a366(%rip),%xmm0        # 44041 <_fini+0x6a5>
    9cdb:	0f 11 00             	movups %xmm0,(%rax)
    9cde:	66 c7 40 20 75 65    	movw   $0x6575,0x20(%rax)
    9ce4:	b9 22 00 00 00       	mov    $0x22,%ecx
    9ce9:	ba 22 00 00 00       	mov    $0x22,%edx
    9cee:	48 89 4c 24 10       	mov    %rcx,0x10(%rsp)
    9cf3:	48 89 44 24 18       	mov    %rax,0x18(%rsp)
    9cf8:	48 89 54 24 20       	mov    %rdx,0x20(%rsp)
    9cfd:	48 8d 5c 24 10       	lea    0x10(%rsp),%rbx
    9d02:	48 89 1c 24          	mov    %rbx,(%rsp)
    9d06:	48 8d 05 73 ef ff ff 	lea    -0x108d(%rip),%rax        # 8c80 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
    9d0d:	48 89 44 24 08       	mov    %rax,0x8(%rsp)
    9d12:	48 8d 3d 2e b1 03 00 	lea    0x3b12e(%rip),%rdi        # 44e47 <anon.d98d5db9594a13d3af44af3bb7bfd0a9.81.llvm.14599618763864219946>
    9d19:	48 8d 15 40 a1 04 00 	lea    0x4a140(%rip),%rdx        # 53e60 <__do_global_dtors_aux_fini_array_entry+0x1b8>
    9d20:	48 89 e6             	mov    %rsp,%rsi
    9d23:	ff 15 5f c1 04 00    	call   *0x4c15f(%rip)        # 55e88 <_GLOBAL_OFFSET_TABLE_+0x6a8>
    9d29:	0f 0b                	ud2
    9d2b:	48 8b 3b             	mov    (%rbx),%rdi
    9d2e:	48 8b 73 08          	mov    0x8(%rbx),%rsi
    9d32:	e8 b9 ed ff ff       	call   8af0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2e3e6030272c8a95E>
    9d37:	ff 15 93 c1 04 00    	call   *0x4c193(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    9d3d:	48 8b 3b             	mov    (%rbx),%rdi
    9d40:	48 8b 73 08          	mov    0x8(%rbx),%rsi
    9d44:	e8 a7 ed ff ff       	call   8af0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2e3e6030272c8a95E>
    9d49:	ff 15 81 c1 04 00    	call   *0x4c181(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    9d4f:	ff 15 7b c1 04 00    	call   *0x4c17b(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    9d55:	ff 15 75 c1 04 00    	call   *0x4c175(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>

0000000000009f20 <string_new>:
    9f20:	53                   	push   %rbx
    9f21:	48 83 ec 40          	sub    $0x40,%rsp
    9f25:	48 85 ff             	test   %rdi,%rdi
    9f28:	0f 84 82 00 00 00    	je     9fb0 <string_new+0x90>
    9f2e:	48 89 fb             	mov    %rdi,%rbx
    9f31:	ff 15 71 bb 04 00    	call   *0x4bb71(%rip)        # 55aa8 <strlen@GLIBC_2.2.5>
    9f37:	48 8d 50 01          	lea    0x1(%rax),%rdx
    9f3b:	48 89 e7             	mov    %rsp,%rdi
    9f3e:	48 89 de             	mov    %rbx,%rsi
    9f41:	ff 15 d9 be 04 00    	call   *0x4bed9(%rip)        # 55e20 <_GLOBAL_OFFSET_TABLE_+0x640>
    9f47:	80 3c 24 00          	cmpb   $0x0,(%rsp)
    9f4b:	0f 85 a2 00 00 00    	jne    9ff3 <string_new+0xd3>
    9f51:	48 8b 74 24 08       	mov    0x8(%rsp),%rsi
    9f56:	48 8b 54 24 10       	mov    0x10(%rsp),%rdx
    9f5b:	48 8d 5c 24 28       	lea    0x28(%rsp),%rbx
    9f60:	48 89 df             	mov    %rbx,%rdi
    9f63:	ff 15 17 ba 04 00    	call   *0x4ba17(%rip)        # 55980 <_GLOBAL_OFFSET_TABLE_+0x1a0>
    9f69:	ff 15 f9 be 04 00    	call   *0x4bef9(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    9f6f:	bf 18 00 00 00       	mov    $0x18,%edi
    9f74:	be 08 00 00 00       	mov    $0x8,%esi
    9f79:	ff 15 f1 be 04 00    	call   *0x4bef1(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    9f7f:	48 85 c0             	test   %rax,%rax
    9f82:	74 17                	je     9f9b <string_new+0x7b>
    9f84:	48 8b 4c 24 38       	mov    0x38(%rsp),%rcx
    9f89:	48 89 48 10          	mov    %rcx,0x10(%rax)
    9f8d:	0f 10 44 24 28       	movups 0x28(%rsp),%xmm0
    9f92:	0f 11 00             	movups %xmm0,(%rax)
    9f95:	48 83 c4 40          	add    $0x40,%rsp
    9f99:	5b                   	pop    %rbx
    9f9a:	c3                   	ret
    9f9b:	bf 08 00 00 00       	mov    $0x8,%edi
    9fa0:	be 18 00 00 00       	mov    $0x18,%esi
    9fa5:	ff 15 15 ba 04 00    	call   *0x4ba15(%rip)        # 559c0 <_GLOBAL_OFFSET_TABLE_+0x1e0>
    9fab:	e9 c8 00 00 00       	jmp    a078 <string_new+0x158>
    9fb0:	ff 15 b2 be 04 00    	call   *0x4beb2(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    9fb6:	bb 24 00 00 00       	mov    $0x24,%ebx
    9fbb:	bf 24 00 00 00       	mov    $0x24,%edi
    9fc0:	be 01 00 00 00       	mov    $0x1,%esi
    9fc5:	ff 15 a5 be 04 00    	call   *0x4bea5(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    9fcb:	48 85 c0             	test   %rax,%rax
    9fce:	74 43                	je     a013 <string_new+0xf3>
    9fd0:	0f 10 05 56 a0 03 00 	movups 0x3a056(%rip),%xmm0        # 4402d <_fini+0x691>
    9fd7:	0f 11 40 10          	movups %xmm0,0x10(%rax)
    9fdb:	0f 10 05 3b a0 03 00 	movups 0x3a03b(%rip),%xmm0        # 4401d <_fini+0x681>
    9fe2:	0f 11 00             	movups %xmm0,(%rax)
    9fe5:	c7 40 20 6d 65 6e 74 	movl   $0x746e656d,0x20(%rax)
    9fec:	b9 24 00 00 00       	mov    $0x24,%ecx
    9ff1:	eb 4a                	jmp    a03d <string_new+0x11d>
    9ff3:	ff 15 6f be 04 00    	call   *0x4be6f(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    9ff9:	bb 1d 00 00 00       	mov    $0x1d,%ebx
    9ffe:	bf 1d 00 00 00       	mov    $0x1d,%edi
    a003:	be 01 00 00 00       	mov    $0x1,%esi
    a008:	ff 15 62 be 04 00    	call   *0x4be62(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    a00e:	48 85 c0             	test   %rax,%rax
    a011:	75 10                	jne    a023 <string_new+0x103>
    a013:	bf 01 00 00 00       	mov    $0x1,%edi
    a018:	48 89 de             	mov    %rbx,%rsi
    a01b:	ff 15 ef bb 04 00    	call   *0x4bbef(%rip)        # 55c10 <_GLOBAL_OFFSET_TABLE_+0x430>
    a021:	eb 55                	jmp    a078 <string_new+0x158>
    a023:	0f 10 05 e3 9f 03 00 	movups 0x39fe3(%rip),%xmm0        # 4400d <_fini+0x671>
    a02a:	0f 11 40 0d          	movups %xmm0,0xd(%rax)
    a02e:	0f 10 05 cb 9f 03 00 	movups 0x39fcb(%rip),%xmm0        # 44000 <_fini+0x664>
    a035:	0f 11 00             	movups %xmm0,(%rax)
    a038:	b9 1d 00 00 00       	mov    $0x1d,%ecx
    a03d:	48 89 0c 24          	mov    %rcx,(%rsp)
    a041:	48 89 44 24 08       	mov    %rax,0x8(%rsp)
    a046:	48 89 4c 24 10       	mov    %rcx,0x10(%rsp)
    a04b:	48 89 e3             	mov    %rsp,%rbx
    a04e:	48 89 5c 24 18       	mov    %rbx,0x18(%rsp)
    a053:	48 8d 05 26 ec ff ff 	lea    -0x13da(%rip),%rax        # 8c80 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
    a05a:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
    a05f:	48 8d 3d e1 ad 03 00 	lea    0x3ade1(%rip),%rdi        # 44e47 <anon.d98d5db9594a13d3af44af3bb7bfd0a9.81.llvm.14599618763864219946>
    a066:	48 8d 15 53 9e 04 00 	lea    0x49e53(%rip),%rdx        # 53ec0 <__do_global_dtors_aux_fini_array_entry+0x218>
    a06d:	48 8d 74 24 18       	lea    0x18(%rsp),%rsi
    a072:	ff 15 10 be 04 00    	call   *0x4be10(%rip)        # 55e88 <_GLOBAL_OFFSET_TABLE_+0x6a8>
    a078:	0f 0b                	ud2
    a07a:	48 8b 3b             	mov    (%rbx),%rdi
    a07d:	48 8b 73 08          	mov    0x8(%rbx),%rsi
    a081:	e8 6a ea ff ff       	call   8af0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2e3e6030272c8a95E>
    a086:	ff 15 44 be 04 00    	call   *0x4be44(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    a08c:	ff 15 3e be 04 00    	call   *0x4be3e(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    a092:	48 8b 3b             	mov    (%rbx),%rdi
    a095:	48 8b 73 08          	mov    0x8(%rbx),%rsi
    a099:	e8 52 ea ff ff       	call   8af0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2e3e6030272c8a95E>
    a09e:	ff 15 2c be 04 00    	call   *0x4be2c(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>

000000000000a750 <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E>:
    a750:	55                   	push   %rbp
    a751:	41 57                	push   %r15
    a753:	41 56                	push   %r14
    a755:	41 55                	push   %r13
    a757:	41 54                	push   %r12
    a759:	53                   	push   %rbx
    a75a:	50                   	push   %rax
    a75b:	49 89 f7             	mov    %rsi,%r15
    a75e:	48 89 fb             	mov    %rdi,%rbx
    a761:	ff 15 01 b7 04 00    	call   *0x4b701(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    a767:	bf 28 00 00 00       	mov    $0x28,%edi
    a76c:	be 08 00 00 00       	mov    $0x8,%esi
    a771:	ff 15 f9 b6 04 00    	call   *0x4b6f9(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    a777:	48 85 c0             	test   %rax,%rax
    a77a:	0f 84 bb 00 00 00    	je     a83b <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E+0xeb>
    a780:	49 89 c6             	mov    %rax,%r14
    a783:	49 8b 47 20          	mov    0x20(%r15),%rax
    a787:	49 89 46 20          	mov    %rax,0x20(%r14)
    a78b:	41 0f 10 07          	movups (%r15),%xmm0
    a78f:	41 0f 10 4f 10       	movups 0x10(%r15),%xmm1
    a794:	41 0f 11 4e 10       	movups %xmm1,0x10(%r14)
    a799:	41 0f 11 06          	movups %xmm0,(%r14)
    a79d:	48 8b 43 08          	mov    0x8(%rbx),%rax
    a7a1:	48 89 04 24          	mov    %rax,(%rsp)
    a7a5:	4c 8b 6b 10          	mov    0x10(%rbx),%r13
    a7a9:	4d 85 ed             	test   %r13,%r13
    a7ac:	74 4c                	je     a7fa <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E+0xaa>
    a7ae:	48 8b 04 24          	mov    (%rsp),%rax
    a7b2:	48 8d 68 20          	lea    0x20(%rax),%rbp
    a7b6:	4c 8d 3d 43 f9 ff ff 	lea    -0x6bd(%rip),%r15        # a100 <_RNvCsdfThw5geRvg_7___rustc14___rust_dealloc>
    a7bd:	eb 1a                	jmp    a7d9 <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E+0x89>
    a7bf:	90                   	nop
    a7c0:	be 18 00 00 00       	mov    $0x18,%esi
    a7c5:	ba 08 00 00 00       	mov    $0x8,%edx
    a7ca:	4c 89 e7             	mov    %r12,%rdi
    a7cd:	41 ff d7             	call   *%r15
    a7d0:	48 83 c5 28          	add    $0x28,%rbp
    a7d4:	49 ff cd             	dec    %r13
    a7d7:	74 21                	je     a7fa <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E+0xaa>
    a7d9:	4c 8b 65 00          	mov    0x0(%rbp),%r12
    a7dd:	4d 85 e4             	test   %r12,%r12
    a7e0:	74 ee                	je     a7d0 <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E+0x80>
    a7e2:	49 8b 34 24          	mov    (%r12),%rsi
    a7e6:	48 85 f6             	test   %rsi,%rsi
    a7e9:	74 d5                	je     a7c0 <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E+0x70>
    a7eb:	49 8b 7c 24 08       	mov    0x8(%r12),%rdi
    a7f0:	ba 01 00 00 00       	mov    $0x1,%edx
    a7f5:	41 ff d7             	call   *%r15
    a7f8:	eb c6                	jmp    a7c0 <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E+0x70>
    a7fa:	48 8b 03             	mov    (%rbx),%rax
    a7fd:	48 85 c0             	test   %rax,%rax
    a800:	74 17                	je     a819 <_ZN13perftest_flat19storage_put_by_take17hb7ddd11407970427E+0xc9>
    a802:	48 c1 e0 03          	shl    $0x3,%rax
    a806:	48 8d 34 80          	lea    (%rax,%rax,4),%rsi
    a80a:	ba 08 00 00 00       	mov    $0x8,%edx
    a80f:	48 8b 3c 24          	mov    (%rsp),%rdi
    a813:	ff 15 f7 b1 04 00    	call   *0x4b1f7(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    a819:	48 c7 03 01 00 00 00 	movq   $0x1,(%rbx)
    a820:	4c 89 73 08          	mov    %r14,0x8(%rbx)
    a824:	48 c7 43 10 01 00 00 00 	movq   $0x1,0x10(%rbx)
    a82c:	48 83 c4 08          	add    $0x8,%rsp
    a830:	5b                   	pop    %rbx
    a831:	41 5c                	pop    %r12
    a833:	41 5d                	pop    %r13
    a835:	41 5e                	pop    %r14
    a837:	41 5f                	pop    %r15
    a839:	5d                   	pop    %rbp
    a83a:	c3                   	ret
    a83b:	bf 08 00 00 00       	mov    $0x8,%edi
    a840:	be 28 00 00 00       	mov    $0x28,%esi
    a845:	ff 15 75 b1 04 00    	call   *0x4b175(%rip)        # 559c0 <_GLOBAL_OFFSET_TABLE_+0x1e0>
    a84b:	0f 0b                	ud2
    a84d:	48 89 c3             	mov    %rax,%rbx
    a850:	49 8b 7f 20          	mov    0x20(%r15),%rdi
    a854:	e8 47 04 00 00       	call   aca0 <_ZN4core3ptr43drop_in_place$LT$perftest_flat..Payload$GT$17head9ff72a6e06c0dE>
    a859:	48 89 df             	mov    %rbx,%rdi
    a85c:	e8 df a7 ff ff       	call   5040 <_Unwind_Resume@plt>
