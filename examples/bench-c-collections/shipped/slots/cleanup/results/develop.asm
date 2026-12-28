time

0000000000001980 <live>:
    1980:	f3 0f 1e fa          	endbr64
    1984:	41 56                	push   %r14
    1986:	41 55                	push   %r13
    1988:	41 54                	push   %r12
    198a:	55                   	push   %rbp
    198b:	53                   	push   %rbx
    198c:	48 85 d2             	test   %rdx,%rdx
    198f:	74 3f                	je     19d0 <live+0x50>
    1991:	49 89 d5             	mov    %rdx,%r13
    1994:	48 89 f5             	mov    %rsi,%rbp
    1997:	49 89 fe             	mov    %rdi,%r14
    199a:	31 db                	xor    %ebx,%ebx
    199c:	45 31 e4             	xor    %r12d,%r12d
    199f:	90                   	nop
    19a0:	48 89 ee             	mov    %rbp,%rsi
    19a3:	4c 89 f7             	mov    %r14,%rdi
    19a6:	ff 15 fc 25 00 00    	call   *0x25fc(%rip)        # 3fa8 <labelled_storage_get_into_init>
    19ac:	84 c0                	test   %al,%al
    19ae:	0f 84 cc f6 ff ff    	je     1080 <live.cold>
    19b4:	48 83 c3 01          	add    $0x1,%rbx
    19b8:	4c 03 65 00          	add    0x0(%rbp),%r12
    19bc:	49 39 dd             	cmp    %rbx,%r13
    19bf:	75 df                	jne    19a0 <live+0x20>
    19c1:	5b                   	pop    %rbx
    19c2:	4c 89 e0             	mov    %r12,%rax
    19c5:	5d                   	pop    %rbp
    19c6:	41 5c                	pop    %r12
    19c8:	41 5d                	pop    %r13
    19ca:	41 5e                	pop    %r14
    19cc:	c3                   	ret
    19cd:	0f 1f 00             	nopl   (%rax)
    19d0:	45 31 e4             	xor    %r12d,%r12d
    19d3:	5b                   	pop    %rbx
    19d4:	5d                   	pop    %rbp
    19d5:	4c 89 e0             	mov    %r12,%rax
    19d8:	41 5c                	pop    %r12
    19da:	41 5d                	pop    %r13
    19dc:	41 5e                	pop    %r14
    19de:	c3                   	ret

0000000000001910 <vacant>:
    1910:	f3 0f 1e fa          	endbr64
    1914:	41 56                	push   %r14
    1916:	41 55                	push   %r13
    1918:	41 54                	push   %r12
    191a:	55                   	push   %rbp
    191b:	53                   	push   %rbx
    191c:	48 85 d2             	test   %rdx,%rdx
    191f:	74 47                	je     1968 <vacant+0x58>
    1921:	49 89 d5             	mov    %rdx,%r13
    1924:	48 89 f3             	mov    %rsi,%rbx
    1927:	49 89 fe             	mov    %rdi,%r14
    192a:	31 ed                	xor    %ebp,%ebp
    192c:	45 31 e4             	xor    %r12d,%r12d
    192f:	90                   	nop
    1930:	48 89 de             	mov    %rbx,%rsi
    1933:	4c 89 f7             	mov    %r14,%rdi
    1936:	ff 15 a4 26 00 00    	call   *0x26a4(%rip)        # 3fe0 <labelled_storage_get_into_uninit>
    193c:	84 c0                	test   %al,%al
    193e:	0f 84 1c f7 ff ff    	je     1060 <vacant.cold>
    1944:	48 83 c5 01          	add    $0x1,%rbp
    1948:	4c 03 23             	add    (%rbx),%r12
    194b:	48 89 df             	mov    %rbx,%rdi
    194e:	ff 15 24 26 00 00    	call   *0x2624(%rip)        # 3f78 <labelled_drop_payload>
    1954:	49 39 ed             	cmp    %rbp,%r13
    1957:	75 d7                	jne    1930 <vacant+0x20>
    1959:	5b                   	pop    %rbx
    195a:	4c 89 e0             	mov    %r12,%rax
    195d:	5d                   	pop    %rbp
    195e:	41 5c                	pop    %r12
    1960:	41 5d                	pop    %r13
    1962:	41 5e                	pop    %r14
    1964:	c3                   	ret
    1965:	0f 1f 00             	nopl   (%rax)
    1968:	45 31 e4             	xor    %r12d,%r12d
    196b:	5b                   	pop    %rbx
    196c:	5d                   	pop    %rbp
    196d:	4c 89 e0             	mov    %r12,%rax
    1970:	41 5c                	pop    %r12
    1972:	41 5d                	pop    %r13
    1974:	41 5e                	pop    %r14
    1976:	c3                   	ret

00000000000018a0 <conditional>:
    18a0:	f3 0f 1e fa          	endbr64
    18a4:	41 56                	push   %r14
    18a6:	41 55                	push   %r13
    18a8:	41 54                	push   %r12
    18aa:	55                   	push   %rbp
    18ab:	53                   	push   %rbx
    18ac:	48 85 d2             	test   %rdx,%rdx
    18af:	74 4f                	je     1900 <conditional+0x60>
    18b1:	49 89 d5             	mov    %rdx,%r13
    18b4:	48 89 f3             	mov    %rsi,%rbx
    18b7:	49 89 fe             	mov    %rdi,%r14
    18ba:	31 ed                	xor    %ebp,%ebp
    18bc:	45 31 e4             	xor    %r12d,%r12d
    18bf:	90                   	nop
    18c0:	48 89 de             	mov    %rbx,%rsi
    18c3:	4c 89 f7             	mov    %r14,%rdi
    18c6:	ff 15 14 27 00 00    	call   *0x2714(%rip)        # 3fe0 <labelled_storage_get_into_uninit>
    18cc:	84 c0                	test   %al,%al
    18ce:	0f 84 6c f7 ff ff    	je     1040 <conditional.cold>
    18d4:	4c 03 23             	add    (%rbx),%r12
    18d7:	48 83 7b 20 00       	cmpq   $0x0,0x20(%rbx)
    18dc:	74 09                	je     18e7 <conditional+0x47>
    18de:	48 89 df             	mov    %rbx,%rdi
    18e1:	ff 15 91 26 00 00    	call   *0x2691(%rip)        # 3f78 <labelled_drop_payload>
    18e7:	48 83 c5 01          	add    $0x1,%rbp
    18eb:	49 39 ed             	cmp    %rbp,%r13
    18ee:	75 d0                	jne    18c0 <conditional+0x20>
    18f0:	5b                   	pop    %rbx
    18f1:	4c 89 e0             	mov    %r12,%rax
    18f4:	5d                   	pop    %rbp
    18f5:	41 5c                	pop    %r12
    18f7:	41 5d                	pop    %r13
    18f9:	41 5e                	pop    %r14
    18fb:	c3                   	ret
    18fc:	0f 1f 40 00          	nopl   0x0(%rax)
    1900:	45 31 e4             	xor    %r12d,%r12d
    1903:	5b                   	pop    %rbx
    1904:	5d                   	pop    %rbp
    1905:	4c 89 e0             	mov    %r12,%rax
    1908:	41 5c                	pop    %r12
    190a:	41 5d                	pop    %r13
    190c:	41 5e                	pop    %r14
    190e:	c3                   	ret

libperftest_c.so

000000000004dcc0 <labelled_storage_get_into_init>:
   4dcc0:	41 57                	push   %r15
   4dcc2:	41 56                	push   %r14
   4dcc4:	53                   	push   %rbx
   4dcc5:	48 83 ec 30          	sub    $0x30,%rsp
   4dcc9:	ff 15 d9 a8 08 00    	call   *0x8a8d9(%rip)        # d85a8 <_GLOBAL_OFFSET_TABLE_+0x7e8>
   4dccf:	48 83 c4 30          	add    $0x30,%rsp
   4dcd3:	5b                   	pop    %rbx
   4dcd4:	41 5e                	pop    %r14
   4dcd6:	41 5f                	pop    %r15
   4dcd8:	c3                   	ret
   4dcd9:	48 89 c7             	mov    %rax,%rdi
   4dcdc:	ff 15 ce b0 08 00    	call   *0x8b0ce(%rip)        # d8db0 <_GLOBAL_OFFSET_TABLE_+0xff0>
   4dce2:	48 89 c3             	mov    %rax,%rbx
   4dce5:	49 89 d6             	mov    %rdx,%r14
   4dce8:	ff 15 f2 af 08 00    	call   *0x8aff2(%rip)        # d8ce0 <_GLOBAL_OFFSET_TABLE_+0xf20>
   4dcee:	bf 17 00 00 00       	mov    $0x17,%edi
   4dcf3:	be 01 00 00 00       	mov    $0x1,%esi
   4dcf8:	ff 15 ea af 08 00    	call   *0x8afea(%rip)        # d8ce8 <_GLOBAL_OFFSET_TABLE_+0xf28>
   4dcfe:	48 85 c0             	test   %rax,%rax
   4dd01:	75 15                	jne    4dd18 <labelled_storage_get_into_init+0x58>
   4dd03:	bf 01 00 00 00       	mov    $0x1,%edi
   4dd08:	be 17 00 00 00       	mov    $0x17,%esi
   4dd0d:	ff 15 3d aa 08 00    	call   *0x8aa3d(%rip)        # d8750 <_GLOBAL_OFFSET_TABLE_+0x990>
   4dd13:	e9 84 00 00 00       	jmp    4dd9c <labelled_storage_get_into_init+0xdc>
   4dd18:	49 89 c7             	mov    %rax,%r15
   4dd1b:	0f 10 05 9f b4 05 00 	movups 0x5b49f(%rip),%xmm0        # a91c1 <anon.06f2e82c38848d330ac75de51c682128.47.llvm.9919185997602889795+0x35>
   4dd22:	0f 11 00             	movups %xmm0,(%rax)
   4dd25:	48 b8 70 61 6e 69 63 	movabs $0x64656b63696e6170,%rax
   4dd2c:	6b 65 64
   4dd2f:	49 89 47 0f          	mov    %rax,0xf(%r15)
   4dd33:	49 8b 06             	mov    (%r14),%rax
   4dd36:	48 85 c0             	test   %rax,%rax
   4dd39:	74 05                	je     4dd40 <labelled_storage_get_into_init+0x80>
   4dd3b:	48 89 df             	mov    %rbx,%rdi
   4dd3e:	ff d0                	call   *%rax
   4dd40:	49 8b 76 08          	mov    0x8(%r14),%rsi
   4dd44:	48 85 f6             	test   %rsi,%rsi
   4dd47:	74 0d                	je     4dd56 <labelled_storage_get_into_init+0x96>
   4dd49:	49 8b 56 10          	mov    0x10(%r14),%rdx
   4dd4d:	48 89 df             	mov    %rbx,%rdi
   4dd50:	ff 15 6a a5 08 00    	call   *0x8a56a(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4dd56:	48 c7 44 24 08 17 00 	movq   $0x17,0x8(%rsp)
   4dd5d:	00 00
   4dd5f:	4c 89 7c 24 10       	mov    %r15,0x10(%rsp)
   4dd64:	48 c7 44 24 18 17 00 	movq   $0x17,0x18(%rsp)
   4dd6b:	00 00
   4dd6d:	48 8d 44 24 08       	lea    0x8(%rsp),%rax
   4dd72:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   4dd77:	48 8d 05 d2 f0 ff ff 	lea    -0xf2e(%rip),%rax        # 4ce50 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
   4dd7e:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   4dd83:	48 8d 3d 50 89 05 00 	lea    0x58950(%rip),%rdi        # a66da <anon.f33aa1ded2a80c46aeba3e9a9e05eecc.13.llvm.8766507091157055119+0xab>
   4dd8a:	48 8d 15 77 6c 08 00 	lea    0x86c77(%rip),%rdx        # d4a08 <anon.06f2e82c38848d330ac75de51c682128.51.llvm.9919185997602889795+0x128>
   4dd91:	48 8d 74 24 20       	lea    0x20(%rsp),%rsi
   4dd96:	ff 15 74 af 08 00    	call   *0x8af74(%rip)        # d8d10 <_GLOBAL_OFFSET_TABLE_+0xf50>
   4dd9c:	0f 0b                	ud2
   4dd9e:	49 8b 76 08          	mov    0x8(%r14),%rsi
   4dda2:	48 85 f6             	test   %rsi,%rsi
   4dda5:	74 33                	je     4ddda <labelled_storage_get_into_init+0x11a>
   4dda7:	49 8b 56 10          	mov    0x10(%r14),%rdx
   4ddab:	48 89 df             	mov    %rbx,%rdi
   4ddae:	ff 15 0c a5 08 00    	call   *0x8a50c(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4ddb4:	ff 15 06 b0 08 00    	call   *0x8b006(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4ddba:	48 8b 7c 24 08       	mov    0x8(%rsp),%rdi
   4ddbf:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   4ddc4:	e8 57 ef ff ff       	call   4cd20 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h763ad2b9bcb7c7b2E>
   4ddc9:	ff 15 f1 af 08 00    	call   *0x8aff1(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4ddcf:	48 89 df             	mov    %rbx,%rdi
   4ddd2:	4c 89 f6             	mov    %r14,%rsi
   4ddd5:	e8 66 ef ff ff       	call   4cd40 <_ZN4core3ptr91drop_in_place$LT$alloc..boxed..Box$LT$dyn$u20$core..any..Any$u2b$core..marker..Send$GT$$GT$17hda7b5b7927fbe772E>
   4ddda:	ff 15 e0 af 08 00    	call   *0x8afe0(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4dde0:	ff 15 d2 b1 08 00    	call   *0x8b1d2(%rip)        # d8fb8 <_GLOBAL_OFFSET_TABLE_+0x11f8>
   4dde6:	ff 15 d4 af 08 00    	call   *0x8afd4(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>

000000000004ddf0 <labelled_storage_get_into_uninit>:
   4ddf0:	41 57                	push   %r15
   4ddf2:	41 56                	push   %r14
   4ddf4:	53                   	push   %rbx
   4ddf5:	48 83 ec 30          	sub    $0x30,%rsp
   4ddf9:	ff 15 61 a3 08 00    	call   *0x8a361(%rip)        # d8160 <_GLOBAL_OFFSET_TABLE_+0x3a0>
   4ddff:	48 83 c4 30          	add    $0x30,%rsp
   4de03:	5b                   	pop    %rbx
   4de04:	41 5e                	pop    %r14
   4de06:	41 5f                	pop    %r15
   4de08:	c3                   	ret
   4de09:	48 89 c7             	mov    %rax,%rdi
   4de0c:	ff 15 9e af 08 00    	call   *0x8af9e(%rip)        # d8db0 <_GLOBAL_OFFSET_TABLE_+0xff0>
   4de12:	48 89 c3             	mov    %rax,%rbx
   4de15:	49 89 d6             	mov    %rdx,%r14
   4de18:	ff 15 c2 ae 08 00    	call   *0x8aec2(%rip)        # d8ce0 <_GLOBAL_OFFSET_TABLE_+0xf20>
   4de1e:	bf 17 00 00 00       	mov    $0x17,%edi
   4de23:	be 01 00 00 00       	mov    $0x1,%esi
   4de28:	ff 15 ba ae 08 00    	call   *0x8aeba(%rip)        # d8ce8 <_GLOBAL_OFFSET_TABLE_+0xf28>
   4de2e:	48 85 c0             	test   %rax,%rax
   4de31:	75 15                	jne    4de48 <labelled_storage_get_into_uninit+0x58>
   4de33:	bf 01 00 00 00       	mov    $0x1,%edi
   4de38:	be 17 00 00 00       	mov    $0x17,%esi
   4de3d:	ff 15 0d a9 08 00    	call   *0x8a90d(%rip)        # d8750 <_GLOBAL_OFFSET_TABLE_+0x990>
   4de43:	e9 84 00 00 00       	jmp    4decc <labelled_storage_get_into_uninit+0xdc>
   4de48:	49 89 c7             	mov    %rax,%r15
   4de4b:	0f 10 05 6f b3 05 00 	movups 0x5b36f(%rip),%xmm0        # a91c1 <anon.06f2e82c38848d330ac75de51c682128.47.llvm.9919185997602889795+0x35>
   4de52:	0f 11 00             	movups %xmm0,(%rax)
   4de55:	48 b8 70 61 6e 69 63 	movabs $0x64656b63696e6170,%rax
   4de5c:	6b 65 64
   4de5f:	49 89 47 0f          	mov    %rax,0xf(%r15)
   4de63:	49 8b 06             	mov    (%r14),%rax
   4de66:	48 85 c0             	test   %rax,%rax
   4de69:	74 05                	je     4de70 <labelled_storage_get_into_uninit+0x80>
   4de6b:	48 89 df             	mov    %rbx,%rdi
   4de6e:	ff d0                	call   *%rax
   4de70:	49 8b 76 08          	mov    0x8(%r14),%rsi
   4de74:	48 85 f6             	test   %rsi,%rsi
   4de77:	74 0d                	je     4de86 <labelled_storage_get_into_uninit+0x96>
   4de79:	49 8b 56 10          	mov    0x10(%r14),%rdx
   4de7d:	48 89 df             	mov    %rbx,%rdi
   4de80:	ff 15 3a a4 08 00    	call   *0x8a43a(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4de86:	48 c7 44 24 08 17 00 	movq   $0x17,0x8(%rsp)
   4de8d:	00 00
   4de8f:	4c 89 7c 24 10       	mov    %r15,0x10(%rsp)
   4de94:	48 c7 44 24 18 17 00 	movq   $0x17,0x18(%rsp)
   4de9b:	00 00
   4de9d:	48 8d 44 24 08       	lea    0x8(%rsp),%rax
   4dea2:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   4dea7:	48 8d 05 a2 ef ff ff 	lea    -0x105e(%rip),%rax        # 4ce50 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
   4deae:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   4deb3:	48 8d 3d 20 88 05 00 	lea    0x58820(%rip),%rdi        # a66da <anon.f33aa1ded2a80c46aeba3e9a9e05eecc.13.llvm.8766507091157055119+0xab>
   4deba:	48 8d 15 5f 6b 08 00 	lea    0x86b5f(%rip),%rdx        # d4a20 <anon.06f2e82c38848d330ac75de51c682128.51.llvm.9919185997602889795+0x140>
   4dec1:	48 8d 74 24 20       	lea    0x20(%rsp),%rsi
   4dec6:	ff 15 44 ae 08 00    	call   *0x8ae44(%rip)        # d8d10 <_GLOBAL_OFFSET_TABLE_+0xf50>
   4decc:	0f 0b                	ud2
   4dece:	49 8b 76 08          	mov    0x8(%r14),%rsi
   4ded2:	48 85 f6             	test   %rsi,%rsi
   4ded5:	74 33                	je     4df0a <labelled_storage_get_into_uninit+0x11a>
   4ded7:	49 8b 56 10          	mov    0x10(%r14),%rdx
   4dedb:	48 89 df             	mov    %rbx,%rdi
   4dede:	ff 15 dc a3 08 00    	call   *0x8a3dc(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4dee4:	ff 15 d6 ae 08 00    	call   *0x8aed6(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4deea:	48 8b 7c 24 08       	mov    0x8(%rsp),%rdi
   4deef:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   4def4:	e8 27 ee ff ff       	call   4cd20 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h763ad2b9bcb7c7b2E>
   4def9:	ff 15 c1 ae 08 00    	call   *0x8aec1(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4deff:	48 89 df             	mov    %rbx,%rdi
   4df02:	4c 89 f6             	mov    %r14,%rsi
   4df05:	e8 36 ee ff ff       	call   4cd40 <_ZN4core3ptr91drop_in_place$LT$alloc..boxed..Box$LT$dyn$u20$core..any..Any$u2b$core..marker..Send$GT$$GT$17hda7b5b7927fbe772E>
   4df0a:	ff 15 b0 ae 08 00    	call   *0x8aeb0(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>
   4df10:	ff 15 a2 b0 08 00    	call   *0x8b0a2(%rip)        # d8fb8 <_GLOBAL_OFFSET_TABLE_+0x11f8>
   4df16:	ff 15 a4 ae 08 00    	call   *0x8aea4(%rip)        # d8dc0 <_GLOBAL_OFFSET_TABLE_+0x1000>

000000000004d4c0 <labelled_drop_payload>:
   4d4c0:	53                   	push   %rbx
   4d4c1:	48 85 ff             	test   %rdi,%rdi
   4d4c4:	74 56                	je     4d51c <labelled_drop_payload+0x5c>
   4d4c6:	48 8b 5f 20          	mov    0x20(%rdi),%rbx
   4d4ca:	48 c7 07 00 00 00 00 	movq   $0x0,(%rdi)
   4d4d1:	c7 47 08 00 00 00 00 	movl   $0x0,0x8(%rdi)
   4d4d8:	48 c7 47 10 00 00 00 	movq   $0x0,0x10(%rdi)
   4d4df:	00
   4d4e0:	c6 47 18 00          	movb   $0x0,0x18(%rdi)
   4d4e4:	48 c7 47 20 00 00 00 	movq   $0x0,0x20(%rdi)
   4d4eb:	00
   4d4ec:	48 85 db             	test   %rbx,%rbx
   4d4ef:	74 2b                	je     4d51c <labelled_drop_payload+0x5c>
   4d4f1:	48 8b 33             	mov    (%rbx),%rsi
   4d4f4:	48 85 f6             	test   %rsi,%rsi
   4d4f7:	74 0f                	je     4d508 <labelled_drop_payload+0x48>
   4d4f9:	48 8b 7b 08          	mov    0x8(%rbx),%rdi
   4d4fd:	ba 01 00 00 00       	mov    $0x1,%edx
   4d502:	ff 15 b8 ad 08 00    	call   *0x8adb8(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4d508:	be 18 00 00 00       	mov    $0x18,%esi
   4d50d:	ba 08 00 00 00       	mov    $0x8,%edx
   4d512:	48 89 df             	mov    %rbx,%rdi
   4d515:	5b                   	pop    %rbx
   4d516:	ff 25 a4 ad 08 00    	jmp    *0x8ada4(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   4d51c:	5b                   	pop    %rbx
   4d51d:	c3                   	ret

00000000000614b0 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17hfcb876d0298b6cdbE>:
   614b0:	55                   	push   %rbp
   614b1:	41 57                	push   %r15
   614b3:	41 56                	push   %r14
   614b5:	41 55                	push   %r13
   614b7:	41 54                	push   %r12
   614b9:	53                   	push   %rbx
   614ba:	48 83 ec 28          	sub    $0x28,%rsp
   614be:	4c 8b 67 10          	mov    0x10(%rdi),%r12
   614c2:	4d 85 e4             	test   %r12,%r12
   614c5:	0f 84 c9 00 00 00    	je     61594 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17hfcb876d0298b6cdbE+0xe4>
   614cb:	48 89 f3             	mov    %rsi,%rbx
   614ce:	48 8b 47 08          	mov    0x8(%rdi),%rax
   614d2:	4c 8b 28             	mov    (%rax),%r13
   614d5:	8b 68 08             	mov    0x8(%rax),%ebp
   614d8:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
   614dd:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
   614e3:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
   614e7:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   614eb:	4c 8b 78 20          	mov    0x20(%rax),%r15
   614ef:	4d 85 ff             	test   %r15,%r15
   614f2:	74 4d                	je     61541 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17hfcb876d0298b6cdbE+0x91>
   614f4:	ff 15 e6 77 07 00    	call   *0x777e6(%rip)        # d8ce0 <_GLOBAL_OFFSET_TABLE_+0xf20>
   614fa:	bf 18 00 00 00       	mov    $0x18,%edi
   614ff:	be 08 00 00 00       	mov    $0x8,%esi
   61504:	ff 15 de 77 07 00    	call   *0x777de(%rip)        # d8ce8 <_GLOBAL_OFFSET_TABLE_+0xf28>
   6150a:	48 85 c0             	test   %rax,%rax
   6150d:	0f 84 96 00 00 00    	je     615a9 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17hfcb876d0298b6cdbE+0xf9>
   61513:	49 89 c6             	mov    %rax,%r14
   61516:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
   6151b:	4c 89 fe             	mov    %r15,%rsi
   6151e:	ff 15 dc 73 07 00    	call   *0x773dc(%rip)        # d8900 <_GLOBAL_OFFSET_TABLE_+0xb40>
   61524:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   61529:	49 89 46 10          	mov    %rax,0x10(%r14)
   6152d:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
   61532:	41 0f 11 06          	movups %xmm0,(%r14)
   61536:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
   6153a:	4d 85 ff             	test   %r15,%r15
   6153d:	75 0e                	jne    6154d <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17hfcb876d0298b6cdbE+0x9d>
   6153f:	eb 36                	jmp    61577 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17hfcb876d0298b6cdbE+0xc7>
   61541:	45 31 f6             	xor    %r14d,%r14d
   61544:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
   61548:	4d 85 ff             	test   %r15,%r15
   6154b:	74 2a                	je     61577 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17hfcb876d0298b6cdbE+0xc7>
   6154d:	49 8b 37             	mov    (%r15),%rsi
   61550:	48 85 f6             	test   %rsi,%rsi
   61553:	74 0f                	je     61564 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17hfcb876d0298b6cdbE+0xb4>
   61555:	49 8b 7f 08          	mov    0x8(%r15),%rdi
   61559:	ba 01 00 00 00       	mov    $0x1,%edx
   6155e:	ff 15 5c 6d 07 00    	call   *0x76d5c(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   61564:	be 18 00 00 00       	mov    $0x18,%esi
   61569:	ba 08 00 00 00       	mov    $0x8,%edx
   6156e:	4c 89 ff             	mov    %r15,%rdi
   61571:	ff 15 49 6d 07 00    	call   *0x76d49(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   61577:	4c 89 2b             	mov    %r13,(%rbx)
   6157a:	89 6b 08             	mov    %ebp,0x8(%rbx)
   6157d:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
   61583:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
   61588:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
   6158d:	88 43 18             	mov    %al,0x18(%rbx)
   61590:	4c 89 73 20          	mov    %r14,0x20(%rbx)
   61594:	4d 85 e4             	test   %r12,%r12
   61597:	0f 95 c0             	setne  %al
   6159a:	48 83 c4 28          	add    $0x28,%rsp
   6159e:	5b                   	pop    %rbx
   6159f:	41 5c                	pop    %r12
   615a1:	41 5d                	pop    %r13
   615a3:	41 5e                	pop    %r14
   615a5:	41 5f                	pop    %r15
   615a7:	5d                   	pop    %rbp
   615a8:	c3                   	ret
   615a9:	bf 08 00 00 00       	mov    $0x8,%edi
   615ae:	be 18 00 00 00       	mov    $0x18,%esi
   615b3:	ff 15 2f 6c 07 00    	call   *0x76c2f(%rip)        # d81e8 <_GLOBAL_OFFSET_TABLE_+0x428>
   615b9:	48 89 c3             	mov    %rax,%rbx
   615bc:	be 18 00 00 00       	mov    $0x18,%esi
   615c1:	ba 08 00 00 00       	mov    $0x8,%edx
   615c6:	4c 89 f7             	mov    %r14,%rdi
   615c9:	ff 15 f1 6c 07 00    	call   *0x76cf1(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   615cf:	48 89 df             	mov    %rbx,%rdi
   615d2:	e8 69 2a fb ff       	call   14040 <_Unwind_Resume@plt>

00000000000615e0 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h6daf3d9770287d21E>:
   615e0:	55                   	push   %rbp
   615e1:	41 57                	push   %r15
   615e3:	41 56                	push   %r14
   615e5:	41 55                	push   %r13
   615e7:	41 54                	push   %r12
   615e9:	53                   	push   %rbx
   615ea:	48 83 ec 28          	sub    $0x28,%rsp
   615ee:	4c 8b 67 10          	mov    0x10(%rdi),%r12
   615f2:	4d 85 e4             	test   %r12,%r12
   615f5:	0f 84 89 00 00 00    	je     61684 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h6daf3d9770287d21E+0xa4>
   615fb:	48 89 f3             	mov    %rsi,%rbx
   615fe:	48 8b 47 08          	mov    0x8(%rdi),%rax
   61602:	4c 8b 28             	mov    (%rax),%r13
   61605:	8b 68 08             	mov    0x8(%rax),%ebp
   61608:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
   6160d:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
   61611:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   61615:	4c 8b 78 20          	mov    0x20(%rax),%r15
   61619:	4d 85 ff             	test   %r15,%r15
   6161c:	74 4c                	je     6166a <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h6daf3d9770287d21E+0x8a>
   6161e:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
   61624:	ff 15 b6 76 07 00    	call   *0x776b6(%rip)        # d8ce0 <_GLOBAL_OFFSET_TABLE_+0xf20>
   6162a:	bf 18 00 00 00       	mov    $0x18,%edi
   6162f:	be 08 00 00 00       	mov    $0x8,%esi
   61634:	ff 15 ae 76 07 00    	call   *0x776ae(%rip)        # d8ce8 <_GLOBAL_OFFSET_TABLE_+0xf28>
   6163a:	48 85 c0             	test   %rax,%rax
   6163d:	74 5a                	je     61699 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h6daf3d9770287d21E+0xb9>
   6163f:	49 89 c6             	mov    %rax,%r14
   61642:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
   61647:	4c 89 fe             	mov    %r15,%rsi
   6164a:	ff 15 b0 72 07 00    	call   *0x772b0(%rip)        # d8900 <_GLOBAL_OFFSET_TABLE_+0xb40>
   61650:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   61655:	49 89 46 10          	mov    %rax,0x10(%r14)
   61659:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
   6165e:	41 0f 11 06          	movups %xmm0,(%r14)
   61662:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
   61668:	eb 03                	jmp    6166d <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h6daf3d9770287d21E+0x8d>
   6166a:	45 31 f6             	xor    %r14d,%r14d
   6166d:	4c 89 2b             	mov    %r13,(%rbx)
   61670:	89 6b 08             	mov    %ebp,0x8(%rbx)
   61673:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
   61678:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
   6167d:	88 43 18             	mov    %al,0x18(%rbx)
   61680:	4c 89 73 20          	mov    %r14,0x20(%rbx)
   61684:	4d 85 e4             	test   %r12,%r12
   61687:	0f 95 c0             	setne  %al
   6168a:	48 83 c4 28          	add    $0x28,%rsp
   6168e:	5b                   	pop    %rbx
   6168f:	41 5c                	pop    %r12
   61691:	41 5d                	pop    %r13
   61693:	41 5e                	pop    %r14
   61695:	41 5f                	pop    %r15
   61697:	5d                   	pop    %rbp
   61698:	c3                   	ret
   61699:	bf 08 00 00 00       	mov    $0x8,%edi
   6169e:	be 18 00 00 00       	mov    $0x18,%esi
   616a3:	ff 15 3f 6b 07 00    	call   *0x76b3f(%rip)        # d81e8 <_GLOBAL_OFFSET_TABLE_+0x428>
   616a9:	48 89 c3             	mov    %rax,%rbx
   616ac:	be 18 00 00 00       	mov    $0x18,%esi
   616b1:	ba 08 00 00 00       	mov    $0x8,%edx
   616b6:	4c 89 f7             	mov    %r14,%rdi
   616b9:	ff 15 01 6c 07 00    	call   *0x76c01(%rip)        # d82c0 <_GLOBAL_OFFSET_TABLE_+0x500>
   616bf:	48 89 df             	mov    %rbx,%rdi
   616c2:	e8 79 29 fb ff       	call   14040 <_Unwind_Resume@plt>
