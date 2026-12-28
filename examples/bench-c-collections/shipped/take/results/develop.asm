time

00000000000019d0 <repeated>:
    19d0:	f3 0f 1e fa          	endbr64
    19d4:	48 85 c9             	test   %rcx,%rcx
    19d7:	0f 84 ab 00 00 00    	je     1a88 <repeated+0xb8>
    19dd:	41 56                	push   %r14
    19df:	4c 8b 35 da 18 00 00 	mov    0x18da(%rip),%r14        # 32c0 <text+0x10>
    19e6:	41 55                	push   %r13
    19e8:	49 89 fd             	mov    %rdi,%r13
    19eb:	41 54                	push   %r12
    19ed:	49 89 cc             	mov    %rcx,%r12
    19f0:	55                   	push   %rbp
    19f1:	31 ed                	xor    %ebp,%ebp
    19f3:	53                   	push   %rbx
    19f4:	48 89 f3             	mov    %rsi,%rbx
    19f7:	84 d2                	test   %dl,%dl
    19f9:	75 45                	jne    1a40 <repeated+0x70>
    19fb:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
    1a00:	48 83 c5 01          	add    $0x1,%rbp
    1a04:	4c 89 73 10          	mov    %r14,0x10(%rbx)
    1a08:	48 89 de             	mov    %rbx,%rsi
    1a0b:	4c 89 ef             	mov    %r13,%rdi
    1a0e:	48 c7 03 2a 00 00 00 	movq   $0x2a,(%rbx)
    1a15:	c7 43 08 07 00 00 00 	movl   $0x7,0x8(%rbx)
    1a1c:	c6 43 18 01          	movb   $0x1,0x18(%rbx)
    1a20:	48 c7 43 20 00 00 00 00 	movq   $0x0,0x20(%rbx)
    1a28:	ff 15 8a 35 00 00    	call   *0x358a(%rip)        # 4fb8 <labelled_storage_put_by_take>
    1a2e:	49 39 ec             	cmp    %rbp,%r12
    1a31:	75 cd                	jne    1a00 <repeated+0x30>
    1a33:	5b                   	pop    %rbx
    1a34:	5d                   	pop    %rbp
    1a35:	41 5c                	pop    %r12
    1a37:	41 5d                	pop    %r13
    1a39:	41 5e                	pop    %r14
    1a3b:	c3                   	ret
    1a3c:	0f 1f 40 00          	nopl   0x0(%rax)
    1a40:	48 8d 3d 69 18 00 00 	lea    0x1869(%rip),%rdi        # 32b0 <text>
    1a47:	be 0e 00 00 00       	mov    $0xe,%esi
    1a4c:	4c 89 73 10          	mov    %r14,0x10(%rbx)
    1a50:	48 83 c5 01          	add    $0x1,%rbp
    1a54:	48 c7 03 2a 00 00 00 	movq   $0x2a,(%rbx)
    1a5b:	c7 43 08 07 00 00 00 	movl   $0x7,0x8(%rbx)
    1a62:	c6 43 18 01          	movb   $0x1,0x18(%rbx)
    1a66:	ff 15 6c 35 00 00    	call   *0x356c(%rip)        # 4fd8 <labelled_string_new>
    1a6c:	48 89 de             	mov    %rbx,%rsi
    1a6f:	4c 89 ef             	mov    %r13,%rdi
    1a72:	48 89 43 20          	mov    %rax,0x20(%rbx)
    1a76:	ff 15 3c 35 00 00    	call   *0x353c(%rip)        # 4fb8 <labelled_storage_put_by_take>
    1a7c:	49 39 ec             	cmp    %rbp,%r12
    1a7f:	75 bf                	jne    1a40 <repeated+0x70>
    1a81:	eb b0                	jmp    1a33 <repeated+0x63>
    1a83:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
    1a88:	c3                   	ret

0000000000001a90 <fresh>:
    1a90:	f3 0f 1e fa          	endbr64
    1a94:	41 56                	push   %r14
    1a96:	41 55                	push   %r13
    1a98:	41 54                	push   %r12
    1a9a:	55                   	push   %rbp
    1a9b:	53                   	push   %rbx
    1a9c:	48 83 ec 30          	sub    $0x30,%rsp
    1aa0:	64 48 8b 04 25 28 00 00 00 	mov    %fs:0x28,%rax
    1aa9:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
    1aae:	31 c0                	xor    %eax,%eax
    1ab0:	48 85 c9             	test   %rcx,%rcx
    1ab3:	74 64                	je     1b19 <fresh+0x89>
    1ab5:	49 89 fc             	mov    %rdi,%r12
    1ab8:	48 89 cd             	mov    %rcx,%rbp
    1abb:	31 db                	xor    %ebx,%ebx
    1abd:	49 be 00 00 00 00 00 00 0c 40 	movabs $0x400c000000000000,%r14
    1ac7:	84 d2                	test   %dl,%dl
    1ac9:	75 75                	jne    1b40 <fresh+0xb0>
    1acb:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
    1ad0:	48 c7 04 24 2a 00 00 00 	movq   $0x2a,(%rsp)
    1ad8:	48 89 e6             	mov    %rsp,%rsi
    1adb:	4c 89 e7             	mov    %r12,%rdi
    1ade:	48 c7 44 24 08 07 00 00 00 	movq   $0x7,0x8(%rsp)
    1ae7:	4c 89 74 24 10       	mov    %r14,0x10(%rsp)
    1aec:	48 c7 44 24 18 01 00 00 00 	movq   $0x1,0x18(%rsp)
    1af5:	48 c7 44 24 20 00 00 00 00 	movq   $0x0,0x20(%rsp)
    1afe:	ff 15 b4 34 00 00    	call   *0x34b4(%rip)        # 4fb8 <labelled_storage_put_by_take>
    1b04:	48 83 7c 24 20 00    	cmpq   $0x0,0x20(%rsp)
    1b0a:	0f 85 b6 f5 ff ff    	jne    10c6 <fresh.cold>
    1b10:	48 83 c3 01          	add    $0x1,%rbx
    1b14:	48 39 dd             	cmp    %rbx,%rbp
    1b17:	75 b7                	jne    1ad0 <fresh+0x40>
    1b19:	48 8b 44 24 28       	mov    0x28(%rsp),%rax
    1b1e:	64 48 2b 04 25 28 00 00 00 	sub    %fs:0x28,%rax
    1b27:	75 70                	jne    1b99 <fresh+0x109>
    1b29:	48 83 c4 30          	add    $0x30,%rsp
    1b2d:	5b                   	pop    %rbx
    1b2e:	5d                   	pop    %rbp
    1b2f:	41 5c                	pop    %r12
    1b31:	41 5d                	pop    %r13
    1b33:	41 5e                	pop    %r14
    1b35:	c3                   	ret
    1b36:	66 2e 0f 1f 84 00 00 00 00 00 	cs nopw 0x0(%rax,%rax,1)
    1b40:	48 8d 3d 69 17 00 00 	lea    0x1769(%rip),%rdi        # 32b0 <text>
    1b47:	be 0e 00 00 00       	mov    $0xe,%esi
    1b4c:	ff 15 86 34 00 00    	call   *0x3486(%rip)        # 4fd8 <labelled_string_new>
    1b52:	4c 89 74 24 10       	mov    %r14,0x10(%rsp)
    1b57:	48 89 e6             	mov    %rsp,%rsi
    1b5a:	4c 89 e7             	mov    %r12,%rdi
    1b5d:	48 c7 04 24 2a 00 00 00 	movq   $0x2a,(%rsp)
    1b65:	48 c7 44 24 08 07 00 00 00 	movq   $0x7,0x8(%rsp)
    1b6e:	48 c7 44 24 18 01 00 00 00 	movq   $0x1,0x18(%rsp)
    1b77:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
    1b7c:	ff 15 36 34 00 00    	call   *0x3436(%rip)        # 4fb8 <labelled_storage_put_by_take>
    1b82:	48 83 7c 24 20 00    	cmpq   $0x0,0x20(%rsp)
    1b88:	0f 85 38 f5 ff ff    	jne    10c6 <fresh.cold>
    1b8e:	48 83 c3 01          	add    $0x1,%rbx
    1b92:	48 39 dd             	cmp    %rbx,%rbp
    1b95:	75 a9                	jne    1b40 <fresh+0xb0>
    1b97:	eb 80                	jmp    1b19 <fresh+0x89>
    1b99:	ff 15 f1 33 00 00    	call   *0x33f1(%rip)        # 4f90 <__stack_chk_fail@GLIBC_2.4>

libperftest_c.so

000000000004e480 <labelled_storage_put_by_take>:
   4e480:	41 57                	push   %r15
   4e482:	41 56                	push   %r14
   4e484:	53                   	push   %rbx
   4e485:	48 83 ec 60          	sub    $0x60,%rsp
   4e489:	48 8b 46 20          	mov    0x20(%rsi),%rax
   4e48d:	48 89 44 24 50       	mov    %rax,0x50(%rsp)
   4e492:	0f 10 06             	movups (%rsi),%xmm0
   4e495:	0f 10 4e 10          	movups 0x10(%rsi),%xmm1
   4e499:	0f 29 4c 24 40       	movaps %xmm1,0x40(%rsp)
   4e49e:	0f 29 44 24 30       	movaps %xmm0,0x30(%rsp)
   4e4a3:	48 c7 06 00 00 00 00 	movq   $0x0,(%rsi)
   4e4aa:	c7 46 08 00 00 00 00 	movl   $0x0,0x8(%rsi)
   4e4b1:	48 c7 46 10 00 00 00 00 	movq   $0x0,0x10(%rsi)
   4e4b9:	c6 46 18 00          	movb   $0x0,0x18(%rsi)
   4e4bd:	48 c7 46 20 00 00 00 00 	movq   $0x0,0x20(%rsi)
   4e4c5:	48 8d 74 24 30       	lea    0x30(%rsp),%rsi
   4e4ca:	ff 15 60 a0 08 00    	call   *0x8a060(%rip)        # d8530 <_GLOBAL_OFFSET_TABLE_+0x770>
   4e4d0:	48 83 c4 60          	add    $0x60,%rsp
   4e4d4:	5b                   	pop    %rbx
   4e4d5:	41 5e                	pop    %r14
   4e4d7:	41 5f                	pop    %r15
   4e4d9:	c3                   	ret
   4e4da:	48 89 c7             	mov    %rax,%rdi
   4e4dd:	ff 15 cd a8 08 00    	call   *0x8a8cd(%rip)        # d8db0 <_GLOBAL_OFFSET_TABLE_+0xff0>
   4e4e3:	48 89 c3             	mov    %rax,%rbx
   4e4e6:	49 89 d6             	mov    %rdx,%r14
   4e4e9:	ff 15 f1 a7 08 00    	call   *0x8a7f1(%rip)        # d8ce0 <_GLOBAL_OFFSET_TABLE_+0xf20>
   4e4ef:	bf 17 00 00 00       	mov    $0x17,%edi
   4e4f4:	be 01 00 00 00       	mov    $0x1,%esi
   4e4f9:	ff 15 e9 a7 08 00    	call   *0x8a7e9(%rip)        # d8ce8 <_GLOBAL_OFFSET_TABLE_+0xf28>
   4e4ff:	48 85 c0             	test   %rax,%rax
   4e502:	75 15                	jne    4e519 <labelled_storage_put_by_take+0x99>
   4e504:	bf 01 00 00 00       	mov    $0x1,%edi
   4e509:	be 17 00 00 00       	mov    $0x17,%esi
   4e50e:	ff 15 3c a2 08 00    	call   *0x8a23c(%rip)        # d8750 <_GLOBAL_OFFSET_TABLE_+0x990>
   4e514:	e9 84 00 00 00       	jmp    4e59d <labelled_storage_put_by_take+0x11d>
   4e519:	49 89 c7             	mov    %rax,%r15
   4e51c:	0f 10 05 aa ac 05 00 	movups 0x5acaa(%rip),%xmm0        # a91cd <anon.06f2e82c38848d330ac75de51c682128.47.llvm.2314986516638844531+0x35>
   4e523:	0f 11 00             	movups %xmm0,(%rax)
   4e526:	48 b8 70 61 6e 69 63 6b 65 64 	movabs $0x64656b63696e6170,%rax
   4e530:	49 89 47 0f          	mov    %rax,0xf(%r15)
   4e534:	49 8b 06             	mov    (%r14),%rax
   4e537:	48 85 c0             	test   %rax,%rax
   4e53a:	74 05                	je     4e541 <labelled_storage_put_by_take+0xc1>
   4e53c:	48 89 df             	mov    %rbx,%rdi
   4e53f:	ff d0                	call   *%rax
   4e541:	49 8b 76 08          	mov    0x8(%r14),%rsi
   4e545:	48 85 f6             	test   %rsi,%rsi
   4e548:	74 0d                	je     4e557 <labelled_storage_put_by_take+0xd7>
   4e54a:	49 8b 56 10          	mov    0x10(%r14),%rdx
   4e54e:	48 89 df             	mov    %rbx,%rdi
   4e551:	ff 15 69 9d 08 00    	call   *0x89d69(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4e557:	48 c7 44 24 08 17 00 00 00 	movq   $0x17,0x8(%rsp)
   4e560:	4c 89 7c 24 10       	mov    %r15,0x10(%rsp)
   4e565:	48 c7 44 24 18 17 00 00 00 	movq   $0x17,0x18(%rsp)
   4e56e:	48 8d 44 24 08       	lea    0x8(%rsp),%rax
   4e573:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   4e578:	48 8d 05 d1 e8 ff ff 	lea    -0x172f(%rip),%rax        # 4ce50 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
   4e57f:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   4e584:	48 8d 3d 53 81 05 00 	lea    0x58153(%rip),%rdi        # a66de <anon.f33aa1ded2a80c46aeba3e9a9e05eecc.13.llvm.577818304724419264+0xad>
   4e58b:	48 8d 15 06 65 08 00 	lea    0x86506(%rip),%rdx        # d4a98 <anon.06f2e82c38848d330ac75de51c682128.51.llvm.2314986516638844531+0x1b8>
   4e592:	48 8d 74 24 20       	lea    0x20(%rsp),%rsi
   4e597:	ff 15 73 a7 08 00    	call   *0x8a773(%rip)        # d8d10 <_GLOBAL_OFFSET_TABLE_+0xf50>
   4e59d:	0f 0b                	ud2
   4e59f:	49 8b 76 08          	mov    0x8(%r14),%rsi
   4e5a3:	48 85 f6             	test   %rsi,%rsi
   4e5a6:	74 33                	je     4e5db <labelled_storage_put_by_take+0x15b>
   4e5a8:	49 8b 56 10          	mov    0x10(%r14),%rdx
   4e5ac:	48 89 df             	mov    %rbx,%rdi
   4e5af:	ff 15 0b 9d 08 00    	call   *0x89d0b(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4e5b5:	ff 15 05 a8 08 00    	call   *0x8a805(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4e5bb:	48 8b 7c 24 08       	mov    0x8(%rsp),%rdi
   4e5c0:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   4e5c5:	e8 56 e7 ff ff       	call   4cd20 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h763ad2b9bcb7c7b2E>
   4e5ca:	ff 15 f0 a7 08 00    	call   *0x8a7f0(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4e5d0:	48 89 df             	mov    %rbx,%rdi
   4e5d3:	4c 89 f6             	mov    %r14,%rsi
   4e5d6:	e8 65 e7 ff ff       	call   4cd40 <_ZN4core3ptr91drop_in_place$LT$alloc..boxed..Box$LT$dyn$u20$core..any..Any$u2b$core..marker..Send$GT$$GT$17hda7b5b7927fbe772E>
   4e5db:	ff 15 df a7 08 00    	call   *0x8a7df(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4e5e1:	ff 15 d1 a9 08 00    	call   *0x8a9d1(%rip)        # d8fb8 <_GLOBAL_OFFSET_TABLE_+0x11f8>
   4e5e7:	ff 15 d3 a7 08 00    	call   *0x8a7d3(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>

000000000004e740 <labelled_string_new>:
   4e740:	41 57                	push   %r15
   4e742:	41 56                	push   %r14
   4e744:	53                   	push   %rbx
   4e745:	48 83 ec 40          	sub    $0x40,%rsp
   4e749:	48 89 f2             	mov    %rsi,%rdx
   4e74c:	48 85 f6             	test   %rsi,%rsi
   4e74f:	be 01 00 00 00       	mov    $0x1,%esi
   4e754:	48 0f 45 f7          	cmovne %rdi,%rsi
   4e758:	48 8d 7c 24 18       	lea    0x18(%rsp),%rdi
   4e75d:	ff 15 a5 a3 08 00    	call   *0x8a3a5(%rip)        # d8b08 <_GLOBAL_OFFSET_TABLE_+0xd48>
   4e763:	ff 15 77 a5 08 00    	call   *0x8a577(%rip)        # d8ce0 <_GLOBAL_OFFSET_TABLE_+0xf20>
   4e769:	bf 18 00 00 00       	mov    $0x18,%edi
   4e76e:	be 08 00 00 00       	mov    $0x8,%esi
   4e773:	ff 15 6f a5 08 00    	call   *0x8a56f(%rip)        # d8ce8 <_GLOBAL_OFFSET_TABLE_+0xf28>
   4e779:	48 85 c0             	test   %rax,%rax
   4e77c:	74 1b                	je     4e799 <labelled_string_new+0x59>
   4e77e:	48 8b 4c 24 28       	mov    0x28(%rsp),%rcx
   4e783:	48 89 48 10          	mov    %rcx,0x10(%rax)
   4e787:	0f 10 44 24 18       	movups 0x18(%rsp),%xmm0
   4e78c:	0f 11 00             	movups %xmm0,(%rax)
   4e78f:	48 83 c4 40          	add    $0x40,%rsp
   4e793:	5b                   	pop    %rbx
   4e794:	41 5e                	pop    %r14
   4e796:	41 5f                	pop    %r15
   4e798:	c3                   	ret
   4e799:	bf 08 00 00 00       	mov    $0x8,%edi
   4e79e:	be 18 00 00 00       	mov    $0x18,%esi
   4e7a3:	ff 15 3f 9a 08 00    	call   *0x89a3f(%rip)        # d81e8 <_GLOBAL_OFFSET_TABLE_+0x428>
   4e7a9:	e9 e2 00 00 00       	jmp    4e890 <labelled_string_new+0x150>
   4e7ae:	48 89 c3             	mov    %rax,%rbx
   4e7b1:	eb 1d                	jmp    4e7d0 <labelled_string_new+0x90>
   4e7b3:	48 89 c3             	mov    %rax,%rbx
   4e7b6:	48 8b 74 24 18       	mov    0x18(%rsp),%rsi
   4e7bb:	48 85 f6             	test   %rsi,%rsi
   4e7be:	74 10                	je     4e7d0 <labelled_string_new+0x90>
   4e7c0:	48 8b 7c 24 20       	mov    0x20(%rsp),%rdi
   4e7c5:	ba 01 00 00 00       	mov    $0x1,%edx
   4e7ca:	ff 15 f0 9a 08 00    	call   *0x89af0(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4e7d0:	48 89 df             	mov    %rbx,%rdi
   4e7d3:	ff 15 d7 a5 08 00    	call   *0x8a5d7(%rip)        # d8db0 <_GLOBAL_OFFSET_TABLE_+0xff0>
   4e7d9:	48 89 c3             	mov    %rax,%rbx
   4e7dc:	49 89 d6             	mov    %rdx,%r14
   4e7df:	ff 15 fb a4 08 00    	call   *0x8a4fb(%rip)        # d8ce0 <_GLOBAL_OFFSET_TABLE_+0xf20>
   4e7e5:	bf 17 00 00 00       	mov    $0x17,%edi
   4e7ea:	be 01 00 00 00       	mov    $0x1,%esi
   4e7ef:	ff 15 f3 a4 08 00    	call   *0x8a4f3(%rip)        # d8ce8 <_GLOBAL_OFFSET_TABLE_+0xf28>
   4e7f5:	48 85 c0             	test   %rax,%rax
   4e7f8:	75 15                	jne    4e80f <labelled_string_new+0xcf>
   4e7fa:	bf 01 00 00 00       	mov    $0x1,%edi
   4e7ff:	be 17 00 00 00       	mov    $0x17,%esi
   4e804:	ff 15 46 9f 08 00    	call   *0x89f46(%rip)        # d8750 <_GLOBAL_OFFSET_TABLE_+0x990>
   4e80a:	e9 81 00 00 00       	jmp    4e890 <labelled_string_new+0x150>
   4e80f:	49 89 c7             	mov    %rax,%r15
   4e812:	0f 10 05 b4 a9 05 00 	movups 0x5a9b4(%rip),%xmm0        # a91cd <anon.06f2e82c38848d330ac75de51c682128.47.llvm.2314986516638844531+0x35>
   4e819:	0f 11 00             	movups %xmm0,(%rax)
   4e81c:	48 b8 70 61 6e 69 63 6b 65 64 	movabs $0x64656b63696e6170,%rax
   4e826:	49 89 47 0f          	mov    %rax,0xf(%r15)
   4e82a:	49 8b 06             	mov    (%r14),%rax
   4e82d:	48 85 c0             	test   %rax,%rax
   4e830:	74 05                	je     4e837 <labelled_string_new+0xf7>
   4e832:	48 89 df             	mov    %rbx,%rdi
   4e835:	ff d0                	call   *%rax
   4e837:	49 8b 76 08          	mov    0x8(%r14),%rsi
   4e83b:	48 85 f6             	test   %rsi,%rsi
   4e83e:	74 0d                	je     4e84d <labelled_string_new+0x10d>
   4e840:	49 8b 56 10          	mov    0x10(%r14),%rdx
   4e844:	48 89 df             	mov    %rbx,%rdi
   4e847:	ff 15 73 9a 08 00    	call   *0x89a73(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4e84d:	48 c7 04 24 17 00 00 00 	movq   $0x17,(%rsp)
   4e855:	4c 89 7c 24 08       	mov    %r15,0x8(%rsp)
   4e85a:	48 c7 44 24 10 17 00 00 00 	movq   $0x17,0x10(%rsp)
   4e863:	48 89 e0             	mov    %rsp,%rax
   4e866:	48 89 44 24 30       	mov    %rax,0x30(%rsp)
   4e86b:	48 8d 05 de e5 ff ff 	lea    -0x1a22(%rip),%rax        # 4ce50 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
   4e872:	48 89 44 24 38       	mov    %rax,0x38(%rsp)
   4e877:	48 8d 3d 60 7e 05 00 	lea    0x57e60(%rip),%rdi        # a66de <anon.f33aa1ded2a80c46aeba3e9a9e05eecc.13.llvm.577818304724419264+0xad>
   4e87e:	48 8d 15 43 62 08 00 	lea    0x86243(%rip),%rdx        # d4ac8 <anon.06f2e82c38848d330ac75de51c682128.51.llvm.2314986516638844531+0x1e8>
   4e885:	48 8d 74 24 30       	lea    0x30(%rsp),%rsi
   4e88a:	ff 15 80 a4 08 00    	call   *0x8a480(%rip)        # d8d10 <_GLOBAL_OFFSET_TABLE_+0xf50>
   4e890:	0f 0b                	ud2
   4e892:	49 8b 76 08          	mov    0x8(%r14),%rsi
   4e896:	48 85 f6             	test   %rsi,%rsi
   4e899:	74 32                	je     4e8cd <labelled_string_new+0x18d>
   4e89b:	49 8b 56 10          	mov    0x10(%r14),%rdx
   4e89f:	48 89 df             	mov    %rbx,%rdi
   4e8a2:	ff 15 18 9a 08 00    	call   *0x89a18(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4e8a8:	ff 15 12 a5 08 00    	call   *0x8a512(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4e8ae:	48 8b 3c 24          	mov    (%rsp),%rdi
   4e8b2:	48 8b 74 24 08       	mov    0x8(%rsp),%rsi
   4e8b7:	e8 64 e4 ff ff       	call   4cd20 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h763ad2b9bcb7c7b2E>
   4e8bc:	ff 15 fe a4 08 00    	call   *0x8a4fe(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4e8c2:	48 89 df             	mov    %rbx,%rdi
   4e8c5:	4c 89 f6             	mov    %r14,%rsi
   4e8c8:	e8 73 e4 ff ff       	call   4cd40 <_ZN4core3ptr91drop_in_place$LT$alloc..boxed..Box$LT$dyn$u20$core..any..Any$u2b$core..marker..Send$GT$$GT$17hda7b5b7927fbe772E>
   4e8cd:	ff 15 ed a4 08 00    	call   *0x8a4ed(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4e8d3:	ff 15 df a6 08 00    	call   *0x8a6df(%rip)        # d8fb8 <_GLOBAL_OFFSET_TABLE_+0x11f8>
   4e8d9:	ff 15 e1 a4 08 00    	call   *0x8a4e1(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>

0000000000061370 <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E>:
   61370:	55                   	push   %rbp
   61371:	41 57                	push   %r15
   61373:	41 56                	push   %r14
   61375:	41 55                	push   %r13
   61377:	41 54                	push   %r12
   61379:	53                   	push   %rbx
   6137a:	50                   	push   %rax
   6137b:	49 89 f7             	mov    %rsi,%r15
   6137e:	48 89 fb             	mov    %rdi,%rbx
   61381:	ff 15 59 79 07 00    	call   *0x77959(%rip)        # d8ce0 <_GLOBAL_OFFSET_TABLE_+0xf20>
   61387:	bf 28 00 00 00       	mov    $0x28,%edi
   6138c:	be 08 00 00 00       	mov    $0x8,%esi
   61391:	ff 15 51 79 07 00    	call   *0x77951(%rip)        # d8ce8 <_GLOBAL_OFFSET_TABLE_+0xf28>
   61397:	48 85 c0             	test   %rax,%rax
   6139a:	0f 84 bb 00 00 00    	je     6145b <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E+0xeb>
   613a0:	49 89 c6             	mov    %rax,%r14
   613a3:	49 8b 47 20          	mov    0x20(%r15),%rax
   613a7:	49 89 46 20          	mov    %rax,0x20(%r14)
   613ab:	41 0f 10 07          	movups (%r15),%xmm0
   613af:	41 0f 10 4f 10       	movups 0x10(%r15),%xmm1
   613b4:	41 0f 11 4e 10       	movups %xmm1,0x10(%r14)
   613b9:	41 0f 11 06          	movups %xmm0,(%r14)
   613bd:	48 8b 43 08          	mov    0x8(%rbx),%rax
   613c1:	48 89 04 24          	mov    %rax,(%rsp)
   613c5:	4c 8b 6b 10          	mov    0x10(%rbx),%r13
   613c9:	4d 85 ed             	test   %r13,%r13
   613cc:	74 4c                	je     6141a <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E+0xaa>
   613ce:	48 8b 04 24          	mov    (%rsp),%rax
   613d2:	48 8d 68 20          	lea    0x20(%rax),%rbp
   613d6:	4c 8d 3d 23 7a ff ff 	lea    -0x85dd(%rip),%r15        # 58e00 <_RNvCsdfThw5geRvg_7___rustc14___rust_dealloc>
   613dd:	eb 1a                	jmp    613f9 <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E+0x89>
   613df:	90                   	nop
   613e0:	be 18 00 00 00       	mov    $0x18,%esi
   613e5:	ba 08 00 00 00       	mov    $0x8,%edx
   613ea:	4c 89 e7             	mov    %r12,%rdi
   613ed:	41 ff d7             	call   *%r15
   613f0:	48 83 c5 28          	add    $0x28,%rbp
   613f4:	49 ff cd             	dec    %r13
   613f7:	74 21                	je     6141a <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E+0xaa>
   613f9:	4c 8b 65 00          	mov    0x0(%rbp),%r12
   613fd:	4d 85 e4             	test   %r12,%r12
   61400:	74 ee                	je     613f0 <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E+0x80>
   61402:	49 8b 34 24          	mov    (%r12),%rsi
   61406:	48 85 f6             	test   %rsi,%rsi
   61409:	74 d5                	je     613e0 <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E+0x70>
   6140b:	49 8b 7c 24 08       	mov    0x8(%r12),%rdi
   61410:	ba 01 00 00 00       	mov    $0x1,%edx
   61415:	41 ff d7             	call   *%r15
   61418:	eb c6                	jmp    613e0 <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E+0x70>
   6141a:	48 8b 03             	mov    (%rbx),%rax
   6141d:	48 85 c0             	test   %rax,%rax
   61420:	74 17                	je     61439 <_ZN13perftest_flat16labelled_storage28labelled_storage_put_by_take17hfc3255623d8697e8E+0xc9>
   61422:	48 c1 e0 03          	shl    $0x3,%rax
   61426:	48 8d 34 80          	lea    (%rax,%rax,4),%rsi
   6142a:	ba 08 00 00 00       	mov    $0x8,%edx
   6142f:	48 8b 3c 24          	mov    (%rsp),%rdi
   61433:	ff 15 87 6e 07 00    	call   *0x76e87(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   61439:	48 c7 03 01 00 00 00 	movq   $0x1,(%rbx)
   61440:	4c 89 73 08          	mov    %r14,0x8(%rbx)
   61444:	48 c7 43 10 01 00 00 00 	movq   $0x1,0x10(%rbx)
   6144c:	48 83 c4 08          	add    $0x8,%rsp
   61450:	5b                   	pop    %rbx
   61451:	41 5c                	pop    %r12
   61453:	41 5d                	pop    %r13
   61455:	41 5e                	pop    %r14
   61457:	41 5f                	pop    %r15
   61459:	5d                   	pop    %rbp
   6145a:	c3                   	ret
   6145b:	bf 08 00 00 00       	mov    $0x8,%edi
   61460:	be 28 00 00 00       	mov    $0x28,%esi
   61465:	ff 15 7d 6d 07 00    	call   *0x76d7d(%rip)        # d81e8 <_GLOBAL_OFFSET_TABLE_+0x428>
   6146b:	0f 0b                	ud2
   6146d:	48 89 c3             	mov    %rax,%rbx
   61470:	49 8b 7f 20          	mov    0x20(%r15),%rdi
   61474:	e8 57 04 00 00       	call   618d0 <_ZN4core3ptr69drop_in_place$LT$perftest_flat..labelled_storage..LabelledPayload$GT$17h48dc844bbc1dc194E>
   61479:	48 89 df             	mov    %rbx,%rdi
   6147c:	e8 bf 2b fb ff       	call   14040 <_Unwind_Resume@plt>
