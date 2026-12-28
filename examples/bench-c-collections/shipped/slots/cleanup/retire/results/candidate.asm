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

0000000000073e80 <labelled_storage_get_into_init>:
   73e80:	41 57                	push   %r15
   73e82:	41 56                	push   %r14
   73e84:	53                   	push   %rbx
   73e85:	48 83 ec 30          	sub    $0x30,%rsp
   73e89:	ff 15 e9 02 06 00    	call   *0x602e9(%rip)        # d4178 <_DYNAMIC+0xac0>
   73e8f:	48 83 c4 30          	add    $0x30,%rsp
   73e93:	5b                   	pop    %rbx
   73e94:	41 5e                	pop    %r14
   73e96:	41 5f                	pop    %r15
   73e98:	c3                   	ret
   73e99:	48 89 c7             	mov    %rax,%rdi
   73e9c:	ff 15 a6 fa 05 00    	call   *0x5faa6(%rip)        # d3948 <_DYNAMIC+0x290>
   73ea2:	48 89 c3             	mov    %rax,%rbx
   73ea5:	49 89 d6             	mov    %rdx,%r14
   73ea8:	ff 15 42 fa 05 00    	call   *0x5fa42(%rip)        # d38f0 <_DYNAMIC+0x238>
   73eae:	bf 17 00 00 00       	mov    $0x17,%edi
   73eb3:	be 01 00 00 00       	mov    $0x1,%esi
   73eb8:	ff 15 3a fa 05 00    	call   *0x5fa3a(%rip)        # d38f8 <_DYNAMIC+0x240>
   73ebe:	48 85 c0             	test   %rax,%rax
   73ec1:	75 15                	jne    73ed8 <labelled_storage_get_into_init+0x58>
   73ec3:	bf 01 00 00 00       	mov    $0x1,%edi
   73ec8:	be 17 00 00 00       	mov    $0x17,%esi
   73ecd:	ff 15 15 fa 05 00    	call   *0x5fa15(%rip)        # d38e8 <_DYNAMIC+0x230>
   73ed3:	e9 84 00 00 00       	jmp    73f5c <labelled_storage_get_into_init+0xdc>
   73ed8:	49 89 c7             	mov    %rax,%r15
   73edb:	0f 10 05 6f 18 fa ff 	movups -0x5e791(%rip),%xmm0        # 15751 <anon.9ef156571bc159877ee1072c2827a17c.47.llvm.10199171678800084010+0x35>
   73ee2:	0f 11 00             	movups %xmm0,(%rax)
   73ee5:	48 b8 70 61 6e 69 63 	movabs $0x64656b63696e6170,%rax
   73eec:	6b 65 64
   73eef:	49 89 47 0f          	mov    %rax,0xf(%r15)
   73ef3:	49 8b 06             	mov    (%r14),%rax
   73ef6:	48 85 c0             	test   %rax,%rax
   73ef9:	74 05                	je     73f00 <labelled_storage_get_into_init+0x80>
   73efb:	48 89 df             	mov    %rbx,%rdi
   73efe:	ff d0                	call   *%rax
   73f00:	49 8b 76 08          	mov    0x8(%r14),%rsi
   73f04:	48 85 f6             	test   %rsi,%rsi
   73f07:	74 0d                	je     73f16 <labelled_storage_get_into_init+0x96>
   73f09:	49 8b 56 10          	mov    0x10(%r14),%rdx
   73f0d:	48 89 df             	mov    %rbx,%rdi
   73f10:	ff 15 fa f9 05 00    	call   *0x5f9fa(%rip)        # d3910 <_DYNAMIC+0x258>
   73f16:	48 c7 44 24 08 17 00 	movq   $0x17,0x8(%rsp)
   73f1d:	00 00
   73f1f:	4c 89 7c 24 10       	mov    %r15,0x10(%rsp)
   73f24:	48 c7 44 24 18 17 00 	movq   $0x17,0x18(%rsp)
   73f2b:	00 00
   73f2d:	48 8d 44 24 08       	lea    0x8(%rsp),%rax
   73f32:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   73f37:	48 8d 05 d2 f0 ff ff 	lea    -0xf2e(%rip),%rax        # 73010 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h9d11f1d81b352ac8E>
   73f3e:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   73f43:	48 8d 3d 45 06 fa ff 	lea    -0x5f9bb(%rip),%rdi        # 1458f <anon.f44eb20b1b051c6b560d9bca5136f405.3.llvm.18346346436850683567+0xa4>
   73f4a:	48 8d 15 07 c7 05 00 	lea    0x5c707(%rip),%rdx        # d0658 <anon.9ef156571bc159877ee1072c2827a17c.51.llvm.10199171678800084010+0x128>
   73f51:	48 8d 74 24 20       	lea    0x20(%rsp),%rsi
   73f56:	ff 15 04 fa 05 00    	call   *0x5fa04(%rip)        # d3960 <_DYNAMIC+0x2a8>
   73f5c:	0f 0b                	ud2
   73f5e:	49 8b 76 08          	mov    0x8(%r14),%rsi
   73f62:	48 85 f6             	test   %rsi,%rsi
   73f65:	74 33                	je     73f9a <labelled_storage_get_into_init+0x11a>
   73f67:	49 8b 56 10          	mov    0x10(%r14),%rdx
   73f6b:	48 89 df             	mov    %rbx,%rdi
   73f6e:	ff 15 9c f9 05 00    	call   *0x5f99c(%rip)        # d3910 <_DYNAMIC+0x258>
   73f74:	ff 15 d6 f9 05 00    	call   *0x5f9d6(%rip)        # d3950 <_DYNAMIC+0x298>
   73f7a:	48 8b 7c 24 08       	mov    0x8(%rsp),%rdi
   73f7f:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   73f84:	e8 57 ef ff ff       	call   72ee0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h7cebd122aa56e395E>
   73f89:	ff 15 c1 f9 05 00    	call   *0x5f9c1(%rip)        # d3950 <_DYNAMIC+0x298>
   73f8f:	48 89 df             	mov    %rbx,%rdi
   73f92:	4c 89 f6             	mov    %r14,%rsi
   73f95:	e8 66 ef ff ff       	call   72f00 <_ZN4core3ptr91drop_in_place$LT$alloc..boxed..Box$LT$dyn$u20$core..any..Any$u2b$core..marker..Send$GT$$GT$17he22a587bbcc6a123E>
   73f9a:	ff 15 b0 f9 05 00    	call   *0x5f9b0(%rip)        # d3950 <_DYNAMIC+0x298>
   73fa0:	ff 15 92 f9 05 00    	call   *0x5f992(%rip)        # d3938 <_DYNAMIC+0x280>
   73fa6:	ff 15 a4 f9 05 00    	call   *0x5f9a4(%rip)        # d3950 <_DYNAMIC+0x298>

0000000000073fb0 <labelled_storage_get_into_uninit>:
   73fb0:	41 57                	push   %r15
   73fb2:	41 56                	push   %r14
   73fb4:	53                   	push   %rbx
   73fb5:	48 83 ec 30          	sub    $0x30,%rsp
   73fb9:	ff 15 c1 01 06 00    	call   *0x601c1(%rip)        # d4180 <_DYNAMIC+0xac8>
   73fbf:	48 83 c4 30          	add    $0x30,%rsp
   73fc3:	5b                   	pop    %rbx
   73fc4:	41 5e                	pop    %r14
   73fc6:	41 5f                	pop    %r15
   73fc8:	c3                   	ret
   73fc9:	48 89 c7             	mov    %rax,%rdi
   73fcc:	ff 15 76 f9 05 00    	call   *0x5f976(%rip)        # d3948 <_DYNAMIC+0x290>
   73fd2:	48 89 c3             	mov    %rax,%rbx
   73fd5:	49 89 d6             	mov    %rdx,%r14
   73fd8:	ff 15 12 f9 05 00    	call   *0x5f912(%rip)        # d38f0 <_DYNAMIC+0x238>
   73fde:	bf 17 00 00 00       	mov    $0x17,%edi
   73fe3:	be 01 00 00 00       	mov    $0x1,%esi
   73fe8:	ff 15 0a f9 05 00    	call   *0x5f90a(%rip)        # d38f8 <_DYNAMIC+0x240>
   73fee:	48 85 c0             	test   %rax,%rax
   73ff1:	75 15                	jne    74008 <labelled_storage_get_into_uninit+0x58>
   73ff3:	bf 01 00 00 00       	mov    $0x1,%edi
   73ff8:	be 17 00 00 00       	mov    $0x17,%esi
   73ffd:	ff 15 e5 f8 05 00    	call   *0x5f8e5(%rip)        # d38e8 <_DYNAMIC+0x230>
   74003:	e9 84 00 00 00       	jmp    7408c <labelled_storage_get_into_uninit+0xdc>
   74008:	49 89 c7             	mov    %rax,%r15
   7400b:	0f 10 05 3f 17 fa ff 	movups -0x5e8c1(%rip),%xmm0        # 15751 <anon.9ef156571bc159877ee1072c2827a17c.47.llvm.10199171678800084010+0x35>
   74012:	0f 11 00             	movups %xmm0,(%rax)
   74015:	48 b8 70 61 6e 69 63 	movabs $0x64656b63696e6170,%rax
   7401c:	6b 65 64
   7401f:	49 89 47 0f          	mov    %rax,0xf(%r15)
   74023:	49 8b 06             	mov    (%r14),%rax
   74026:	48 85 c0             	test   %rax,%rax
   74029:	74 05                	je     74030 <labelled_storage_get_into_uninit+0x80>
   7402b:	48 89 df             	mov    %rbx,%rdi
   7402e:	ff d0                	call   *%rax
   74030:	49 8b 76 08          	mov    0x8(%r14),%rsi
   74034:	48 85 f6             	test   %rsi,%rsi
   74037:	74 0d                	je     74046 <labelled_storage_get_into_uninit+0x96>
   74039:	49 8b 56 10          	mov    0x10(%r14),%rdx
   7403d:	48 89 df             	mov    %rbx,%rdi
   74040:	ff 15 ca f8 05 00    	call   *0x5f8ca(%rip)        # d3910 <_DYNAMIC+0x258>
   74046:	48 c7 44 24 08 17 00 	movq   $0x17,0x8(%rsp)
   7404d:	00 00
   7404f:	4c 89 7c 24 10       	mov    %r15,0x10(%rsp)
   74054:	48 c7 44 24 18 17 00 	movq   $0x17,0x18(%rsp)
   7405b:	00 00
   7405d:	48 8d 44 24 08       	lea    0x8(%rsp),%rax
   74062:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   74067:	48 8d 05 a2 ef ff ff 	lea    -0x105e(%rip),%rax        # 73010 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h9d11f1d81b352ac8E>
   7406e:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   74073:	48 8d 3d 15 05 fa ff 	lea    -0x5faeb(%rip),%rdi        # 1458f <anon.f44eb20b1b051c6b560d9bca5136f405.3.llvm.18346346436850683567+0xa4>
   7407a:	48 8d 15 ef c5 05 00 	lea    0x5c5ef(%rip),%rdx        # d0670 <anon.9ef156571bc159877ee1072c2827a17c.51.llvm.10199171678800084010+0x140>
   74081:	48 8d 74 24 20       	lea    0x20(%rsp),%rsi
   74086:	ff 15 d4 f8 05 00    	call   *0x5f8d4(%rip)        # d3960 <_DYNAMIC+0x2a8>
   7408c:	0f 0b                	ud2
   7408e:	49 8b 76 08          	mov    0x8(%r14),%rsi
   74092:	48 85 f6             	test   %rsi,%rsi
   74095:	74 33                	je     740ca <labelled_storage_get_into_uninit+0x11a>
   74097:	49 8b 56 10          	mov    0x10(%r14),%rdx
   7409b:	48 89 df             	mov    %rbx,%rdi
   7409e:	ff 15 6c f8 05 00    	call   *0x5f86c(%rip)        # d3910 <_DYNAMIC+0x258>
   740a4:	ff 15 a6 f8 05 00    	call   *0x5f8a6(%rip)        # d3950 <_DYNAMIC+0x298>
   740aa:	48 8b 7c 24 08       	mov    0x8(%rsp),%rdi
   740af:	48 8b 74 24 10       	mov    0x10(%rsp),%rsi
   740b4:	e8 27 ee ff ff       	call   72ee0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h7cebd122aa56e395E>
   740b9:	ff 15 91 f8 05 00    	call   *0x5f891(%rip)        # d3950 <_DYNAMIC+0x298>
   740bf:	48 89 df             	mov    %rbx,%rdi
   740c2:	4c 89 f6             	mov    %r14,%rsi
   740c5:	e8 36 ee ff ff       	call   72f00 <_ZN4core3ptr91drop_in_place$LT$alloc..boxed..Box$LT$dyn$u20$core..any..Any$u2b$core..marker..Send$GT$$GT$17he22a587bbcc6a123E>
   740ca:	ff 15 80 f8 05 00    	call   *0x5f880(%rip)        # d3950 <_DYNAMIC+0x298>
   740d0:	ff 15 62 f8 05 00    	call   *0x5f862(%rip)        # d3938 <_DYNAMIC+0x280>
   740d6:	ff 15 74 f8 05 00    	call   *0x5f874(%rip)        # d3950 <_DYNAMIC+0x298>

0000000000073680 <labelled_drop_payload>:
   73680:	53                   	push   %rbx
   73681:	48 85 ff             	test   %rdi,%rdi
   73684:	74 56                	je     736dc <labelled_drop_payload+0x5c>
   73686:	48 8b 5f 20          	mov    0x20(%rdi),%rbx
   7368a:	48 c7 07 00 00 00 00 	movq   $0x0,(%rdi)
   73691:	c7 47 08 00 00 00 00 	movl   $0x0,0x8(%rdi)
   73698:	48 c7 47 10 00 00 00 	movq   $0x0,0x10(%rdi)
   7369f:	00
   736a0:	c6 47 18 00          	movb   $0x0,0x18(%rdi)
   736a4:	48 c7 47 20 00 00 00 	movq   $0x0,0x20(%rdi)
   736ab:	00
   736ac:	48 85 db             	test   %rbx,%rbx
   736af:	74 2b                	je     736dc <labelled_drop_payload+0x5c>
   736b1:	48 8b 33             	mov    (%rbx),%rsi
   736b4:	48 85 f6             	test   %rsi,%rsi
   736b7:	74 0f                	je     736c8 <labelled_drop_payload+0x48>
   736b9:	48 8b 7b 08          	mov    0x8(%rbx),%rdi
   736bd:	ba 01 00 00 00       	mov    $0x1,%edx
   736c2:	ff 15 48 02 06 00    	call   *0x60248(%rip)        # d3910 <_DYNAMIC+0x258>
   736c8:	be 18 00 00 00       	mov    $0x18,%esi
   736cd:	ba 08 00 00 00       	mov    $0x8,%edx
   736d2:	48 89 df             	mov    %rbx,%rdi
   736d5:	5b                   	pop    %rbx
   736d6:	ff 25 34 02 06 00    	jmp    *0x60234(%rip)        # d3910 <_DYNAMIC+0x258>
   736dc:	5b                   	pop    %rbx
   736dd:	c3                   	ret

000000000008ace0 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E>:
   8ace0:	55                   	push   %rbp
   8ace1:	41 57                	push   %r15
   8ace3:	41 56                	push   %r14
   8ace5:	41 55                	push   %r13
   8ace7:	41 54                	push   %r12
   8ace9:	53                   	push   %rbx
   8acea:	48 83 ec 28          	sub    $0x28,%rsp
   8acee:	4c 8b 67 10          	mov    0x10(%rdi),%r12
   8acf2:	4d 85 e4             	test   %r12,%r12
   8acf5:	0f 84 c9 00 00 00    	je     8adc4 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xe4>
   8acfb:	48 89 f3             	mov    %rsi,%rbx
   8acfe:	48 8b 47 08          	mov    0x8(%rdi),%rax
   8ad02:	4c 8b 28             	mov    (%rax),%r13
   8ad05:	8b 68 08             	mov    0x8(%rax),%ebp
   8ad08:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
   8ad0d:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
   8ad13:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
   8ad17:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   8ad1b:	4c 8b 78 20          	mov    0x20(%rax),%r15
   8ad1f:	4d 85 ff             	test   %r15,%r15
   8ad22:	74 4d                	je     8ad71 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0x91>
   8ad24:	ff 15 c6 8b 04 00    	call   *0x48bc6(%rip)        # d38f0 <_DYNAMIC+0x238>
   8ad2a:	bf 18 00 00 00       	mov    $0x18,%edi
   8ad2f:	be 08 00 00 00       	mov    $0x8,%esi
   8ad34:	ff 15 be 8b 04 00    	call   *0x48bbe(%rip)        # d38f8 <_DYNAMIC+0x240>
   8ad3a:	48 85 c0             	test   %rax,%rax
   8ad3d:	0f 84 96 00 00 00    	je     8add9 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xf9>
   8ad43:	49 89 c6             	mov    %rax,%r14
   8ad46:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
   8ad4b:	4c 89 fe             	mov    %r15,%rsi
   8ad4e:	ff 15 bc 8f 04 00    	call   *0x48fbc(%rip)        # d3d10 <_DYNAMIC+0x658>
   8ad54:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   8ad59:	49 89 46 10          	mov    %rax,0x10(%r14)
   8ad5d:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
   8ad62:	41 0f 11 06          	movups %xmm0,(%r14)
   8ad66:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
   8ad6a:	4d 85 ff             	test   %r15,%r15
   8ad6d:	75 0e                	jne    8ad7d <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0x9d>
   8ad6f:	eb 36                	jmp    8ada7 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xc7>
   8ad71:	45 31 f6             	xor    %r14d,%r14d
   8ad74:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
   8ad78:	4d 85 ff             	test   %r15,%r15
   8ad7b:	74 2a                	je     8ada7 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xc7>
   8ad7d:	49 8b 37             	mov    (%r15),%rsi
   8ad80:	48 85 f6             	test   %rsi,%rsi
   8ad83:	74 0f                	je     8ad94 <_ZN13perftest_flat16labelled_storage30labelled_storage_get_into_init17he5ad2a34ae8a1579E+0xb4>
   8ad85:	49 8b 7f 08          	mov    0x8(%r15),%rdi
   8ad89:	ba 01 00 00 00       	mov    $0x1,%edx
   8ad8e:	ff 15 7c 8b 04 00    	call   *0x48b7c(%rip)        # d3910 <_DYNAMIC+0x258>
   8ad94:	be 18 00 00 00       	mov    $0x18,%esi
   8ad99:	ba 08 00 00 00       	mov    $0x8,%edx
   8ad9e:	4c 89 ff             	mov    %r15,%rdi
   8ada1:	ff 15 69 8b 04 00    	call   *0x48b69(%rip)        # d3910 <_DYNAMIC+0x258>
   8ada7:	4c 89 2b             	mov    %r13,(%rbx)
   8adaa:	89 6b 08             	mov    %ebp,0x8(%rbx)
   8adad:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
   8adb3:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
   8adb8:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
   8adbd:	88 43 18             	mov    %al,0x18(%rbx)
   8adc0:	4c 89 73 20          	mov    %r14,0x20(%rbx)
   8adc4:	4d 85 e4             	test   %r12,%r12
   8adc7:	0f 95 c0             	setne  %al
   8adca:	48 83 c4 28          	add    $0x28,%rsp
   8adce:	5b                   	pop    %rbx
   8adcf:	41 5c                	pop    %r12
   8add1:	41 5d                	pop    %r13
   8add3:	41 5e                	pop    %r14
   8add5:	41 5f                	pop    %r15
   8add7:	5d                   	pop    %rbp
   8add8:	c3                   	ret
   8add9:	bf 08 00 00 00       	mov    $0x8,%edi
   8adde:	be 18 00 00 00       	mov    $0x18,%esi
   8ade3:	ff 15 3f 8b 04 00    	call   *0x48b3f(%rip)        # d3928 <_DYNAMIC+0x270>
   8ade9:	48 89 c3             	mov    %rax,%rbx
   8adec:	be 18 00 00 00       	mov    $0x18,%esi
   8adf1:	ba 08 00 00 00       	mov    $0x8,%edx
   8adf6:	4c 89 f7             	mov    %r14,%rdi
   8adf9:	ff 15 11 8b 04 00    	call   *0x48b11(%rip)        # d3910 <_DYNAMIC+0x258>
   8adff:	48 89 df             	mov    %rbx,%rdi
   8ae02:	e8 99 2c 04 00       	call   cdaa0 <_Unwind_Resume@plt>

000000000008ae10 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E>:
   8ae10:	55                   	push   %rbp
   8ae11:	41 57                	push   %r15
   8ae13:	41 56                	push   %r14
   8ae15:	41 55                	push   %r13
   8ae17:	41 54                	push   %r12
   8ae19:	53                   	push   %rbx
   8ae1a:	48 83 ec 28          	sub    $0x28,%rsp
   8ae1e:	4c 8b 67 10          	mov    0x10(%rdi),%r12
   8ae22:	4d 85 e4             	test   %r12,%r12
   8ae25:	0f 84 89 00 00 00    	je     8aeb4 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E+0xa4>
   8ae2b:	48 89 f3             	mov    %rsi,%rbx
   8ae2e:	48 8b 47 08          	mov    0x8(%rdi),%rax
   8ae32:	4c 8b 28             	mov    (%rax),%r13
   8ae35:	8b 68 08             	mov    0x8(%rax),%ebp
   8ae38:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
   8ae3d:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
   8ae41:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   8ae45:	4c 8b 78 20          	mov    0x20(%rax),%r15
   8ae49:	4d 85 ff             	test   %r15,%r15
   8ae4c:	74 4c                	je     8ae9a <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E+0x8a>
   8ae4e:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
   8ae54:	ff 15 96 8a 04 00    	call   *0x48a96(%rip)        # d38f0 <_DYNAMIC+0x238>
   8ae5a:	bf 18 00 00 00       	mov    $0x18,%edi
   8ae5f:	be 08 00 00 00       	mov    $0x8,%esi
   8ae64:	ff 15 8e 8a 04 00    	call   *0x48a8e(%rip)        # d38f8 <_DYNAMIC+0x240>
   8ae6a:	48 85 c0             	test   %rax,%rax
   8ae6d:	74 5a                	je     8aec9 <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E+0xb9>
   8ae6f:	49 89 c6             	mov    %rax,%r14
   8ae72:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
   8ae77:	4c 89 fe             	mov    %r15,%rsi
   8ae7a:	ff 15 90 8e 04 00    	call   *0x48e90(%rip)        # d3d10 <_DYNAMIC+0x658>
   8ae80:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   8ae85:	49 89 46 10          	mov    %rax,0x10(%r14)
   8ae89:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
   8ae8e:	41 0f 11 06          	movups %xmm0,(%r14)
   8ae92:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
   8ae98:	eb 03                	jmp    8ae9d <_ZN13perftest_flat16labelled_storage32labelled_storage_get_into_uninit17h856eb5a550032be2E+0x8d>
   8ae9a:	45 31 f6             	xor    %r14d,%r14d
   8ae9d:	4c 89 2b             	mov    %r13,(%rbx)
   8aea0:	89 6b 08             	mov    %ebp,0x8(%rbx)
   8aea3:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
   8aea8:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
   8aead:	88 43 18             	mov    %al,0x18(%rbx)
   8aeb0:	4c 89 73 20          	mov    %r14,0x20(%rbx)
   8aeb4:	4d 85 e4             	test   %r12,%r12
   8aeb7:	0f 95 c0             	setne  %al
   8aeba:	48 83 c4 28          	add    $0x28,%rsp
   8aebe:	5b                   	pop    %rbx
   8aebf:	41 5c                	pop    %r12
   8aec1:	41 5d                	pop    %r13
   8aec3:	41 5e                	pop    %r14
   8aec5:	41 5f                	pop    %r15
   8aec7:	5d                   	pop    %rbp
   8aec8:	c3                   	ret
   8aec9:	bf 08 00 00 00       	mov    $0x8,%edi
   8aece:	be 18 00 00 00       	mov    $0x18,%esi
   8aed3:	ff 15 4f 8a 04 00    	call   *0x48a4f(%rip)        # d3928 <_DYNAMIC+0x270>
   8aed9:	48 89 c3             	mov    %rax,%rbx
   8aedc:	be 18 00 00 00       	mov    $0x18,%esi
   8aee1:	ba 08 00 00 00       	mov    $0x8,%edx
   8aee6:	4c 89 f7             	mov    %r14,%rdi
   8aee9:	ff 15 21 8a 04 00    	call   *0x48a21(%rip)        # d3910 <_DYNAMIC+0x258>
   8aeef:	48 89 df             	mov    %rbx,%rdi
   8aef2:	e8 a9 2b 04 00       	call   cdaa0 <_Unwind_Resume@plt>
