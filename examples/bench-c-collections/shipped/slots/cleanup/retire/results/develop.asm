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

0000000000073e70 <labelled_storage_get_into_init>:
   73e70:	41 57                	push   %r15
   73e72:	41 56                	push   %r14
   73e74:	53                   	push   %rbx
   73e75:	48 83 ec 30          	sub    $0x30,%rsp
   73e79:	ff 15 e9 02 06 00    	call   *0x602e9(%rip)        # d4168 <_DYNAMIC+0xac0>
   73e7f:	48 83 c4 30          	add    $0x30,%rsp
   73e83:	5b                   	pop    %rbx
   73e84:	41 5e                	pop    %r14
   73e86:	41 5f                	pop    %r15
   73e88:	c3                   	ret
   73e89:	48 89 c7             	mov    %rax,%rdi
   73e8c:	ff 15 a6 fa 05 00    	call   *0x5faa6(%rip)        # d3938 <_DYNAMIC+0x290>
   73e92:	48 89 c3             	mov    %rax,%rbx
   73e95:	49 89 d6             	mov    %rdx,%r14
   73e98:	ff 15 42 fa 05 00    	call   *0x5fa42(%rip)        # d38e0 <_DYNAMIC+0x238>
   73e9e:	bf 17 00 00 00       	mov    $0x17,%edi
   73ea3:	be 01 00 00 00       	mov    $0x1,%esi
   73ea8:	ff 15 3a fa 05 00    	call   *0x5fa3a(%rip)        # d38e8 <_DYNAMIC+0x240>
   73eae:	48 85 c0             	test   %rax,%rax
   73eb1:	75 15                	jne    73ec8 <labelled_storage_get_into_init+0x58>
   73eb3:	bf 01 00 00 00       	mov    $0x1,%edi
   73eb8:	be 17 00 00 00       	mov    $0x17,%esi
   73ebd:	ff 15 15 fa 05 00    	call   *0x5fa15(%rip)        # d38d8 <_DYNAMIC+0x230>
   73ec3:	e9 84 00 00 00       	jmp    73f4c <labelled_storage_get_into_init+0xdc>
   73ec8:	49 89 c7             	mov    %rax,%r15
   73ecb:	0f 10 05 73 18 fa ff 	movups -0x5e78d(%rip),%xmm0        # 15745 <anon.9ef156571bc159877ee1072c2827a17c.47.llvm.8178379152457452385+0x35>
   73ed2:	0f 11 00             	movups %xmm0,(%rax)
   73ed5:	48 b8 70 61 6e 69 63 	movabs $0x64656b63696e6170,%rax
   73edc:	6b 65 64
   73edf:	49 89 47 0f          	mov    %rax,0xf(%r15)
   73ee3:	49 8b 06             	mov    (%r14),%rax
   73ee6:	48 85 c0             	test   %rax,%rax
   73ee9:	74 05                	je     73ef0 <labelled_storage_get_into_init+0x80>
   73eeb:	48 89 df             	mov    %rbx,%rdi
   73eee:	ff d0                	call   *%rax
   73ef0:	49 8b 76 08          	mov    0x8(%r14),%rsi
   73ef4:	48 85 f6             	test   %rsi,%rsi
   73ef7:	74 0d                	je     73f06 <labelled_storage_get_into_init+0x96>
   73ef9:	49 8b 56 10          	mov    0x10(%r14),%rdx
   73efd:	48 89 df             	mov    %rbx,%rdi
   73f00:	ff 15 fa f9 05 00    	call   *0x5f9fa(%rip)        # d3900 <_DYNAMIC+0x258>
   73f06:	48 c7 44 24 08 17 00 	movq   $0x17,0x8(%rsp)
   73f0d:	00 00
   73f0f:	4c 89 7c 24 10       	mov    %r15,0x10(%rsp)
   73f14:	48 c7 44 24 18 17 00 	movq   $0x17,0x18(%rsp)
   73f1b:	00 00
   73f1d:	48 8d 44 24 08       	lea    0x8(%rsp),%rax
   73f22:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   73f27:	48 8d 05 d2 f0 ff ff 	lea    -0xf2e(%rip),%rax        # 73000 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h9d11f1d81b352ac8E>
   73f2e:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   73f33:	48 8d 3d 42 04 fa ff 	lea    -0x5fbbe(%rip),%rdi        # 1437c <anon.f44eb20b1b051c6b560d9bca5136f405.3.llvm.18346346436850683567+0xa4>
   73f3a:	48 8d 15 07 c7 05 00 	lea    0x5c707(%rip),%rdx        # d0648 <anon.9ef156571bc159877ee1072c2827a17c.51.llvm.8178379152457452385+0x128>
   73f41:	48 8d 74 24 20       	lea    0x20(%rsp),%rsi
   73f46:	ff 15 04 fa 05 00    	call   *0x5fa04(%rip)        # d3950 <_DYNAMIC+0x2a8>
   73f4c:	0f 0b                	ud2
   73f4e:	49 8b 76 08          	mov    0x8(%r14),%rsi
   73f52:	48 85 f6             	test   %rsi,%rsi
   73f55:	74 33                	je     73f8a <labelled_storage_get_into_init+0x11a>
   73f57:	49 8b 56 10          	mov    0x10(%r14),%rdx
   73f5b:	48 89 df             	mov    %rbx,%rdi
   73f5e:	ff 15 9c f9 05 00    	call   *0x5f99c(%rip)        # d3900 <_DYNAMIC+0x258>
   73f64:	ff 15 d6 f9 05 00    	call   *0x5f9d6(%rip)        # d3940 <_DYNAMIC+0x298>
   73f6a:	48 8b 7c 24 08       	mov    0x8(%rsp),%rdi
   73f6f:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   73f74:	e8 57 ef ff ff       	call   72ed0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h7cebd122aa56e395E>
   73f79:	ff 15 c1 f9 05 00    	call   *0x5f9c1(%rip)        # d3940 <_DYNAMIC+0x298>
   73f7f:	48 89 df             	mov    %rbx,%rdi
   73f82:	4c 89 f6             	mov    %r14,%rsi
   73f85:	e8 66 ef ff ff       	call   72ef0 <_ZN4core3ptr91drop_in_place$LT$alloc..boxed..Box$LT$dyn$u20$core..any..Any$u2b$core..marker..Send$GT$$GT$17he22a587bbcc6a123E>
   73f8a:	ff 15 b0 f9 05 00    	call   *0x5f9b0(%rip)        # d3940 <_DYNAMIC+0x298>
   73f90:	ff 15 92 f9 05 00    	call   *0x5f992(%rip)        # d3928 <_DYNAMIC+0x280>
   73f96:	ff 15 a4 f9 05 00    	call   *0x5f9a4(%rip)        # d3940 <_DYNAMIC+0x298>

0000000000073fa0 <labelled_storage_get_into_uninit>:
   73fa0:	41 57                	push   %r15
   73fa2:	41 56                	push   %r14
   73fa4:	53                   	push   %rbx
   73fa5:	48 83 ec 30          	sub    $0x30,%rsp
   73fa9:	ff 15 c1 01 06 00    	call   *0x601c1(%rip)        # d4170 <_DYNAMIC+0xac8>
   73faf:	48 83 c4 30          	add    $0x30,%rsp
   73fb3:	5b                   	pop    %rbx
   73fb4:	41 5e                	pop    %r14
   73fb6:	41 5f                	pop    %r15
   73fb8:	c3                   	ret
   73fb9:	48 89 c7             	mov    %rax,%rdi
   73fbc:	ff 15 76 f9 05 00    	call   *0x5f976(%rip)        # d3938 <_DYNAMIC+0x290>
   73fc2:	48 89 c3             	mov    %rax,%rbx
   73fc5:	49 89 d6             	mov    %rdx,%r14
   73fc8:	ff 15 12 f9 05 00    	call   *0x5f912(%rip)        # d38e0 <_DYNAMIC+0x238>
   73fce:	bf 17 00 00 00       	mov    $0x17,%edi
   73fd3:	be 01 00 00 00       	mov    $0x1,%esi
   73fd8:	ff 15 0a f9 05 00    	call   *0x5f90a(%rip)        # d38e8 <_DYNAMIC+0x240>
   73fde:	48 85 c0             	test   %rax,%rax
   73fe1:	75 15                	jne    73ff8 <labelled_storage_get_into_uninit+0x58>
   73fe3:	bf 01 00 00 00       	mov    $0x1,%edi
   73fe8:	be 17 00 00 00       	mov    $0x17,%esi
   73fed:	ff 15 e5 f8 05 00    	call   *0x5f8e5(%rip)        # d38d8 <_DYNAMIC+0x230>
   73ff3:	e9 84 00 00 00       	jmp    7407c <labelled_storage_get_into_uninit+0xdc>
   73ff8:	49 89 c7             	mov    %rax,%r15
   73ffb:	0f 10 05 43 17 fa ff 	movups -0x5e8bd(%rip),%xmm0        # 15745 <anon.9ef156571bc159877ee1072c2827a17c.47.llvm.8178379152457452385+0x35>
   74002:	0f 11 00             	movups %xmm0,(%rax)
   74005:	48 b8 70 61 6e 69 63 	movabs $0x64656b63696e6170,%rax
   7400c:	6b 65 64
   7400f:	49 89 47 0f          	mov    %rax,0xf(%r15)
   74013:	49 8b 06             	mov    (%r14),%rax
   74016:	48 85 c0             	test   %rax,%rax
   74019:	74 05                	je     74020 <labelled_storage_get_into_uninit+0x80>
   7401b:	48 89 df             	mov    %rbx,%rdi
   7401e:	ff d0                	call   *%rax
   74020:	49 8b 76 08          	mov    0x8(%r14),%rsi
   74024:	48 85 f6             	test   %rsi,%rsi
   74027:	74 0d                	je     74036 <labelled_storage_get_into_uninit+0x96>
   74029:	49 8b 56 10          	mov    0x10(%r14),%rdx
   7402d:	48 89 df             	mov    %rbx,%rdi
   74030:	ff 15 ca f8 05 00    	call   *0x5f8ca(%rip)        # d3900 <_DYNAMIC+0x258>
   74036:	48 c7 44 24 08 17 00 	movq   $0x17,0x8(%rsp)
   7403d:	00 00
   7403f:	4c 89 7c 24 10       	mov    %r15,0x10(%rsp)
   74044:	48 c7 44 24 18 17 00 	movq   $0x17,0x18(%rsp)
   7404b:	00 00
   7404d:	48 8d 44 24 08       	lea    0x8(%rsp),%rax
   74052:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   74057:	48 8d 05 a2 ef ff ff 	lea    -0x105e(%rip),%rax        # 73000 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h9d11f1d81b352ac8E>
   7405e:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   74063:	48 8d 3d 12 03 fa ff 	lea    -0x5fcee(%rip),%rdi        # 1437c <anon.f44eb20b1b051c6b560d9bca5136f405.3.llvm.18346346436850683567+0xa4>
   7406a:	48 8d 15 ef c5 05 00 	lea    0x5c5ef(%rip),%rdx        # d0660 <anon.9ef156571bc159877ee1072c2827a17c.51.llvm.8178379152457452385+0x140>
   74071:	48 8d 74 24 20       	lea    0x20(%rsp),%rsi
   74076:	ff 15 d4 f8 05 00    	call   *0x5f8d4(%rip)        # d3950 <_DYNAMIC+0x2a8>
   7407c:	0f 0b                	ud2
   7407e:	49 8b 76 08          	mov    0x8(%r14),%rsi
   74082:	48 85 f6             	test   %rsi,%rsi
   74085:	74 33                	je     740ba <labelled_storage_get_into_uninit+0x11a>
   74087:	49 8b 56 10          	mov    0x10(%r14),%rdx
   7408b:	48 89 df             	mov    %rbx,%rdi
   7408e:	ff 15 6c f8 05 00    	call   *0x5f86c(%rip)        # d3900 <_DYNAMIC+0x258>
   74094:	ff 15 a6 f8 05 00    	call   *0x5f8a6(%rip)        # d3940 <_DYNAMIC+0x298>
   7409a:	48 8b 7c 24 08       	mov    0x8(%rsp),%rdi
   7409f:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   740a4:	e8 27 ee ff ff       	call   72ed0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h7cebd122aa56e395E>
   740a9:	ff 15 91 f8 05 00    	call   *0x5f891(%rip)        # d3940 <_DYNAMIC+0x298>
   740af:	48 89 df             	mov    %rbx,%rdi
   740b2:	4c 89 f6             	mov    %r14,%rsi
   740b5:	e8 36 ee ff ff       	call   72ef0 <_ZN4core3ptr91drop_in_place$LT$alloc..boxed..Box$LT$dyn$u20$core..any..Any$u2b$core..marker..Send$GT$$GT$17he22a587bbcc6a123E>
   740ba:	ff 15 80 f8 05 00    	call   *0x5f880(%rip)        # d3940 <_DYNAMIC+0x298>
   740c0:	ff 15 62 f8 05 00    	call   *0x5f862(%rip)        # d3928 <_DYNAMIC+0x280>
   740c6:	ff 15 74 f8 05 00    	call   *0x5f874(%rip)        # d3940 <_DYNAMIC+0x298>

0000000000073670 <labelled_drop_payload>:
   73670:	53                   	push   %rbx
   73671:	48 85 ff             	test   %rdi,%rdi
   73674:	74 56                	je     736cc <labelled_drop_payload+0x5c>
   73676:	48 8b 5f 20          	mov    0x20(%rdi),%rbx
   7367a:	48 c7 07 00 00 00 00 	movq   $0x0,(%rdi)
   73681:	c7 47 08 00 00 00 00 	movl   $0x0,0x8(%rdi)
   73688:	48 c7 47 10 00 00 00 	movq   $0x0,0x10(%rdi)
   7368f:	00
   73690:	c6 47 18 00          	movb   $0x0,0x18(%rdi)
   73694:	48 c7 47 20 00 00 00 	movq   $0x0,0x20(%rdi)
   7369b:	00
   7369c:	48 85 db             	test   %rbx,%rbx
   7369f:	74 2b                	je     736cc <labelled_drop_payload+0x5c>
   736a1:	48 8b 33             	mov    (%rbx),%rsi
   736a4:	48 85 f6             	test   %rsi,%rsi
   736a7:	74 0f                	je     736b8 <labelled_drop_payload+0x48>
   736a9:	48 8b 7b 08          	mov    0x8(%rbx),%rdi
   736ad:	ba 01 00 00 00       	mov    $0x1,%edx
   736b2:	ff 15 48 02 06 00    	call   *0x60248(%rip)        # d3900 <_DYNAMIC+0x258>
   736b8:	be 18 00 00 00       	mov    $0x18,%esi
   736bd:	ba 08 00 00 00       	mov    $0x8,%edx
   736c2:	48 89 df             	mov    %rbx,%rdi
   736c5:	5b                   	pop    %rbx
   736c6:	ff 25 34 02 06 00    	jmp    *0x60234(%rip)        # d3900 <_DYNAMIC+0x258>
   736cc:	5b                   	pop    %rbx
   736cd:	c3                   	ret

000000000008acd0 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E>:
   8acd0:	55                   	push   %rbp
   8acd1:	41 57                	push   %r15
   8acd3:	41 56                	push   %r14
   8acd5:	41 55                	push   %r13
   8acd7:	41 54                	push   %r12
   8acd9:	53                   	push   %rbx
   8acda:	48 83 ec 28          	sub    $0x28,%rsp
   8acde:	4c 8b 67 10          	mov    0x10(%rdi),%r12
   8ace2:	4d 85 e4             	test   %r12,%r12
   8ace5:	0f 84 c9 00 00 00    	je     8adb4 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xe4>
   8aceb:	48 89 f3             	mov    %rsi,%rbx
   8acee:	48 8b 47 08          	mov    0x8(%rdi),%rax
   8acf2:	4c 8b 28             	mov    (%rax),%r13
   8acf5:	8b 68 08             	mov    0x8(%rax),%ebp
   8acf8:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
   8acfd:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
   8ad03:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
   8ad07:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   8ad0b:	4c 8b 78 20          	mov    0x20(%rax),%r15
   8ad0f:	4d 85 ff             	test   %r15,%r15
   8ad12:	74 4d                	je     8ad61 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0x91>
   8ad14:	ff 15 c6 8b 04 00    	call   *0x48bc6(%rip)        # d38e0 <_DYNAMIC+0x238>
   8ad1a:	bf 18 00 00 00       	mov    $0x18,%edi
   8ad1f:	be 08 00 00 00       	mov    $0x8,%esi
   8ad24:	ff 15 be 8b 04 00    	call   *0x48bbe(%rip)        # d38e8 <_DYNAMIC+0x240>
   8ad2a:	48 85 c0             	test   %rax,%rax
   8ad2d:	0f 84 96 00 00 00    	je     8adc9 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xf9>
   8ad33:	49 89 c6             	mov    %rax,%r14
   8ad36:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
   8ad3b:	4c 89 fe             	mov    %r15,%rsi
   8ad3e:	ff 15 bc 8f 04 00    	call   *0x48fbc(%rip)        # d3d00 <_DYNAMIC+0x658>
   8ad44:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   8ad49:	49 89 46 10          	mov    %rax,0x10(%r14)
   8ad4d:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
   8ad52:	41 0f 11 06          	movups %xmm0,(%r14)
   8ad56:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
   8ad5a:	4d 85 ff             	test   %r15,%r15
   8ad5d:	75 0e                	jne    8ad6d <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0x9d>
   8ad5f:	eb 36                	jmp    8ad97 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xc7>
   8ad61:	45 31 f6             	xor    %r14d,%r14d
   8ad64:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
   8ad68:	4d 85 ff             	test   %r15,%r15
   8ad6b:	74 2a                	je     8ad97 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xc7>
   8ad6d:	49 8b 37             	mov    (%r15),%rsi
   8ad70:	48 85 f6             	test   %rsi,%rsi
   8ad73:	74 0f                	je     8ad84 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xb4>
   8ad75:	49 8b 7f 08          	mov    0x8(%r15),%rdi
   8ad79:	ba 01 00 00 00       	mov    $0x1,%edx
   8ad7e:	ff 15 7c 8b 04 00    	call   *0x48b7c(%rip)        # d3900 <_DYNAMIC+0x258>
   8ad84:	be 18 00 00 00       	mov    $0x18,%esi
   8ad89:	ba 08 00 00 00       	mov    $0x8,%edx
   8ad8e:	4c 89 ff             	mov    %r15,%rdi
   8ad91:	ff 15 69 8b 04 00    	call   *0x48b69(%rip)        # d3900 <_DYNAMIC+0x258>
   8ad97:	4c 89 2b             	mov    %r13,(%rbx)
   8ad9a:	89 6b 08             	mov    %ebp,0x8(%rbx)
   8ad9d:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
   8ada3:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
   8ada8:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
   8adad:	88 43 18             	mov    %al,0x18(%rbx)
   8adb0:	4c 89 73 20          	mov    %r14,0x20(%rbx)
   8adb4:	4d 85 e4             	test   %r12,%r12
   8adb7:	0f 95 c0             	setne  %al
   8adba:	48 83 c4 28          	add    $0x28,%rsp
   8adbe:	5b                   	pop    %rbx
   8adbf:	41 5c                	pop    %r12
   8adc1:	41 5d                	pop    %r13
   8adc3:	41 5e                	pop    %r14
   8adc5:	41 5f                	pop    %r15
   8adc7:	5d                   	pop    %rbp
   8adc8:	c3                   	ret
   8adc9:	bf 08 00 00 00       	mov    $0x8,%edi
   8adce:	be 18 00 00 00       	mov    $0x18,%esi
   8add3:	ff 15 3f 8b 04 00    	call   *0x48b3f(%rip)        # d3918 <_DYNAMIC+0x270>
   8add9:	48 89 c3             	mov    %rax,%rbx
   8addc:	be 18 00 00 00       	mov    $0x18,%esi
   8ade1:	ba 08 00 00 00       	mov    $0x8,%edx
   8ade6:	4c 89 f7             	mov    %r14,%rdi
   8ade9:	ff 15 11 8b 04 00    	call   *0x48b11(%rip)        # d3900 <_DYNAMIC+0x258>
   8adef:	48 89 df             	mov    %rbx,%rdi
   8adf2:	e8 99 2c 04 00       	call   cda90 <_Unwind_Resume@plt>

000000000008ae00 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E>:
   8ae00:	55                   	push   %rbp
   8ae01:	41 57                	push   %r15
   8ae03:	41 56                	push   %r14
   8ae05:	41 55                	push   %r13
   8ae07:	41 54                	push   %r12
   8ae09:	53                   	push   %rbx
   8ae0a:	48 83 ec 28          	sub    $0x28,%rsp
   8ae0e:	4c 8b 67 10          	mov    0x10(%rdi),%r12
   8ae12:	4d 85 e4             	test   %r12,%r12
   8ae15:	0f 84 89 00 00 00    	je     8aea4 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E+0xa4>
   8ae1b:	48 89 f3             	mov    %rsi,%rbx
   8ae1e:	48 8b 47 08          	mov    0x8(%rdi),%rax
   8ae22:	4c 8b 28             	mov    (%rax),%r13
   8ae25:	8b 68 08             	mov    0x8(%rax),%ebp
   8ae28:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
   8ae2d:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
   8ae31:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   8ae35:	4c 8b 78 20          	mov    0x20(%rax),%r15
   8ae39:	4d 85 ff             	test   %r15,%r15
   8ae3c:	74 4c                	je     8ae8a <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E+0x8a>
   8ae3e:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
   8ae44:	ff 15 96 8a 04 00    	call   *0x48a96(%rip)        # d38e0 <_DYNAMIC+0x238>
   8ae4a:	bf 18 00 00 00       	mov    $0x18,%edi
   8ae4f:	be 08 00 00 00       	mov    $0x8,%esi
   8ae54:	ff 15 8e 8a 04 00    	call   *0x48a8e(%rip)        # d38e8 <_DYNAMIC+0x240>
   8ae5a:	48 85 c0             	test   %rax,%rax
   8ae5d:	74 5a                	je     8aeb9 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E+0xb9>
   8ae5f:	49 89 c6             	mov    %rax,%r14
   8ae62:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
   8ae67:	4c 89 fe             	mov    %r15,%rsi
   8ae6a:	ff 15 90 8e 04 00    	call   *0x48e90(%rip)        # d3d00 <_DYNAMIC+0x658>
   8ae70:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   8ae75:	49 89 46 10          	mov    %rax,0x10(%r14)
   8ae79:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
   8ae7e:	41 0f 11 06          	movups %xmm0,(%r14)
   8ae82:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
   8ae88:	eb 03                	jmp    8ae8d <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E+0x8d>
   8ae8a:	45 31 f6             	xor    %r14d,%r14d
   8ae8d:	4c 89 2b             	mov    %r13,(%rbx)
   8ae90:	89 6b 08             	mov    %ebp,0x8(%rbx)
   8ae93:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
   8ae98:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
   8ae9d:	88 43 18             	mov    %al,0x18(%rbx)
   8aea0:	4c 89 73 20          	mov    %r14,0x20(%rbx)
   8aea4:	4d 85 e4             	test   %r12,%r12
   8aea7:	0f 95 c0             	setne  %al
   8aeaa:	48 83 c4 28          	add    $0x28,%rsp
   8aeae:	5b                   	pop    %rbx
   8aeaf:	41 5c                	pop    %r12
   8aeb1:	41 5d                	pop    %r13
   8aeb3:	41 5e                	pop    %r14
   8aeb5:	41 5f                	pop    %r15
   8aeb7:	5d                   	pop    %rbp
   8aeb8:	c3                   	ret
   8aeb9:	bf 08 00 00 00       	mov    $0x8,%edi
   8aebe:	be 18 00 00 00       	mov    $0x18,%esi
   8aec3:	ff 15 4f 8a 04 00    	call   *0x48a4f(%rip)        # d3918 <_DYNAMIC+0x270>
   8aec9:	48 89 c3             	mov    %rax,%rbx
   8aecc:	be 18 00 00 00       	mov    $0x18,%esi
   8aed1:	ba 08 00 00 00       	mov    $0x8,%edx
   8aed6:	4c 89 f7             	mov    %r14,%rdi
   8aed9:	ff 15 21 8a 04 00    	call   *0x48a21(%rip)        # d3900 <_DYNAMIC+0x258>
   8aedf:	48 89 df             	mov    %rbx,%rdi
   8aee2:	e8 a9 2b 04 00       	call   cda90 <_Unwind_Resume@plt>
