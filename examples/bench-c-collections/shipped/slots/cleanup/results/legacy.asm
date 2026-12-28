time

0000000000001970 <live>:
    1970:	f3 0f 1e fa          	endbr64
    1974:	41 56                	push   %r14
    1976:	41 55                	push   %r13
    1978:	41 54                	push   %r12
    197a:	55                   	push   %rbp
    197b:	53                   	push   %rbx
    197c:	48 85 d2             	test   %rdx,%rdx
    197f:	74 3f                	je     19c0 <live+0x50>
    1981:	49 89 d5             	mov    %rdx,%r13
    1984:	48 89 f5             	mov    %rsi,%rbp
    1987:	49 89 fe             	mov    %rdi,%r14
    198a:	31 db                	xor    %ebx,%ebx
    198c:	45 31 e4             	xor    %r12d,%r12d
    198f:	90                   	nop
    1990:	48 89 ee             	mov    %rbp,%rsi
    1993:	4c 89 f7             	mov    %r14,%rdi
    1996:	ff 15 4c 26 00 00    	call   *0x264c(%rip)        # 3fe8 <storage_get_into_init>
    199c:	84 c0                	test   %al,%al
    199e:	0f 84 dc f6 ff ff    	je     1080 <live.cold>
    19a4:	48 83 c3 01          	add    $0x1,%rbx
    19a8:	4c 03 65 00          	add    0x0(%rbp),%r12
    19ac:	49 39 dd             	cmp    %rbx,%r13
    19af:	75 df                	jne    1990 <live+0x20>
    19b1:	5b                   	pop    %rbx
    19b2:	4c 89 e0             	mov    %r12,%rax
    19b5:	5d                   	pop    %rbp
    19b6:	41 5c                	pop    %r12
    19b8:	41 5d                	pop    %r13
    19ba:	41 5e                	pop    %r14
    19bc:	c3                   	ret
    19bd:	0f 1f 00             	nopl   (%rax)
    19c0:	45 31 e4             	xor    %r12d,%r12d
    19c3:	5b                   	pop    %rbx
    19c4:	5d                   	pop    %rbp
    19c5:	4c 89 e0             	mov    %r12,%rax
    19c8:	41 5c                	pop    %r12
    19ca:	41 5d                	pop    %r13
    19cc:	41 5e                	pop    %r14
    19ce:	c3                   	ret

0000000000001900 <vacant>:
    1900:	f3 0f 1e fa          	endbr64
    1904:	41 56                	push   %r14
    1906:	41 55                	push   %r13
    1908:	41 54                	push   %r12
    190a:	55                   	push   %rbp
    190b:	53                   	push   %rbx
    190c:	48 85 d2             	test   %rdx,%rdx
    190f:	74 4f                	je     1960 <vacant+0x60>
    1911:	49 89 d5             	mov    %rdx,%r13
    1914:	48 89 f3             	mov    %rsi,%rbx
    1917:	49 89 fe             	mov    %rdi,%r14
    191a:	31 ed                	xor    %ebp,%ebp
    191c:	45 31 e4             	xor    %r12d,%r12d
    191f:	90                   	nop
    1920:	48 89 de             	mov    %rbx,%rsi
    1923:	4c 89 f7             	mov    %r14,%rdi
    1926:	ff 15 9c 26 00 00    	call   *0x269c(%rip)        # 3fc8 <storage_get_into_uninit>
    192c:	84 c0                	test   %al,%al
    192e:	0f 84 2c f7 ff ff    	je     1060 <vacant.cold>
    1934:	48 8b 7b 20          	mov    0x20(%rbx),%rdi
    1938:	4c 03 23             	add    (%rbx),%r12
    193b:	48 85 ff             	test   %rdi,%rdi
    193e:	74 06                	je     1946 <vacant+0x46>
    1940:	ff 15 b2 26 00 00    	call   *0x26b2(%rip)        # 3ff8 <string_drop>
    1946:	48 83 c5 01          	add    $0x1,%rbp
    194a:	49 39 ed             	cmp    %rbp,%r13
    194d:	75 d1                	jne    1920 <vacant+0x20>
    194f:	5b                   	pop    %rbx
    1950:	4c 89 e0             	mov    %r12,%rax
    1953:	5d                   	pop    %rbp
    1954:	41 5c                	pop    %r12
    1956:	41 5d                	pop    %r13
    1958:	41 5e                	pop    %r14
    195a:	c3                   	ret
    195b:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
    1960:	45 31 e4             	xor    %r12d,%r12d
    1963:	5b                   	pop    %rbx
    1964:	5d                   	pop    %rbp
    1965:	4c 89 e0             	mov    %r12,%rax
    1968:	41 5c                	pop    %r12
    196a:	41 5d                	pop    %r13
    196c:	41 5e                	pop    %r14
    196e:	c3                   	ret

0000000000001890 <conditional>:
    1890:	f3 0f 1e fa          	endbr64
    1894:	41 56                	push   %r14
    1896:	41 55                	push   %r13
    1898:	41 54                	push   %r12
    189a:	55                   	push   %rbp
    189b:	53                   	push   %rbx
    189c:	48 85 d2             	test   %rdx,%rdx
    189f:	74 4f                	je     18f0 <conditional+0x60>
    18a1:	49 89 d5             	mov    %rdx,%r13
    18a4:	48 89 f3             	mov    %rsi,%rbx
    18a7:	49 89 fe             	mov    %rdi,%r14
    18aa:	31 ed                	xor    %ebp,%ebp
    18ac:	45 31 e4             	xor    %r12d,%r12d
    18af:	90                   	nop
    18b0:	48 89 de             	mov    %rbx,%rsi
    18b3:	4c 89 f7             	mov    %r14,%rdi
    18b6:	ff 15 0c 27 00 00    	call   *0x270c(%rip)        # 3fc8 <storage_get_into_uninit>
    18bc:	84 c0                	test   %al,%al
    18be:	0f 84 7c f7 ff ff    	je     1040 <conditional.cold>
    18c4:	4c 03 23             	add    (%rbx),%r12
    18c7:	48 83 7b 20 00       	cmpq   $0x0,0x20(%rbx)
    18cc:	74 09                	je     18d7 <conditional+0x47>
    18ce:	48 89 df             	mov    %rbx,%rdi
    18d1:	ff 15 e9 26 00 00    	call   *0x26e9(%rip)        # 3fc0 <payload_drop>
    18d7:	48 83 c5 01          	add    $0x1,%rbp
    18db:	49 39 ed             	cmp    %rbp,%r13
    18de:	75 d0                	jne    18b0 <conditional+0x20>
    18e0:	5b                   	pop    %rbx
    18e1:	4c 89 e0             	mov    %r12,%rax
    18e4:	5d                   	pop    %rbp
    18e5:	41 5c                	pop    %r12
    18e7:	41 5d                	pop    %r13
    18e9:	41 5e                	pop    %r14
    18eb:	c3                   	ret
    18ec:	0f 1f 40 00          	nopl   0x0(%rax)
    18f0:	45 31 e4             	xor    %r12d,%r12d
    18f3:	5b                   	pop    %rbx
    18f4:	5d                   	pop    %rbp
    18f5:	4c 89 e0             	mov    %r12,%rax
    18f8:	41 5c                	pop    %r12
    18fa:	41 5d                	pop    %r13
    18fc:	41 5e                	pop    %r14
    18fe:	c3                   	ret

libperftest_c.so

0000000000009440 <storage_get_into_init>:
    9440:	53                   	push   %rbx
    9441:	48 83 ec 30          	sub    $0x30,%rsp
    9445:	48 85 ff             	test   %rdi,%rdi
    9448:	74 15                	je     945f <storage_get_into_init+0x1f>
    944a:	48 85 f6             	test   %rsi,%rsi
    944d:	0f 84 83 00 00 00    	je     94d6 <storage_get_into_init+0x96>
    9453:	ff 15 57 c4 04 00    	call   *0x4c457(%rip)        # 558b0 <_GLOBAL_OFFSET_TABLE_+0xd0>
    9459:	48 83 c4 30          	add    $0x30,%rsp
    945d:	5b                   	pop    %rbx
    945e:	c3                   	ret
    945f:	ff 15 03 ca 04 00    	call   *0x4ca03(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    9465:	bf 14 00 00 00       	mov    $0x14,%edi
    946a:	be 01 00 00 00       	mov    $0x1,%esi
    946f:	ff 15 fb c9 04 00    	call   *0x4c9fb(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    9475:	48 85 c0             	test   %rax,%rax
    9478:	74 77                	je     94f1 <storage_get_into_init+0xb1>
    947a:	0f 10 05 09 ac 03 00 	movups 0x3ac09(%rip),%xmm0        # 4408a <_fini+0x6ee>
    9481:	0f 11 00             	movups %xmm0,(%rax)
    9484:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
    948b:	48 c7 44 24 18 14 00 	movq   $0x14,0x18(%rsp)
    9492:	00 00
    9494:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
    9499:	48 c7 44 24 28 14 00 	movq   $0x14,0x28(%rsp)
    94a0:	00 00
    94a2:	48 8d 5c 24 18       	lea    0x18(%rsp),%rbx
    94a7:	48 89 5c 24 08       	mov    %rbx,0x8(%rsp)
    94ac:	48 8d 05 cd f7 ff ff 	lea    -0x833(%rip),%rax        # 8c80 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
    94b3:	48 89 44 24 10       	mov    %rax,0x10(%rsp)
    94b8:	48 8d 3d 86 b9 03 00 	lea    0x3b986(%rip),%rdi        # 44e45 <anon.d98d5db9594a13d3af44af3bb7bfd0a9.81.llvm.14599618763864219946>
    94bf:	48 8d 15 da a8 04 00 	lea    0x4a8da(%rip),%rdx        # 53da0 <__do_global_dtors_aux_fini_array_entry+0xf8>
    94c6:	48 8d 74 24 08       	lea    0x8(%rsp),%rsi
    94cb:	ff 15 b7 c9 04 00    	call   *0x4c9b7(%rip)        # 55e88 <_GLOBAL_OFFSET_TABLE_+0x6a8>
    94d1:	e9 84 00 00 00       	jmp    955a <storage_get_into_init+0x11a>
    94d6:	ff 15 8c c9 04 00    	call   *0x4c98c(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    94dc:	bf 14 00 00 00       	mov    $0x14,%edi
    94e1:	be 01 00 00 00       	mov    $0x1,%esi
    94e6:	ff 15 84 c9 04 00    	call   *0x4c984(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    94ec:	48 85 c0             	test   %rax,%rax
    94ef:	75 12                	jne    9503 <storage_get_into_init+0xc3>
    94f1:	bf 01 00 00 00       	mov    $0x1,%edi
    94f6:	be 14 00 00 00       	mov    $0x14,%esi
    94fb:	ff 15 0f c7 04 00    	call   *0x4c70f(%rip)        # 55c10 <_GLOBAL_OFFSET_TABLE_+0x430>
    9501:	eb 57                	jmp    955a <storage_get_into_init+0x11a>
    9503:	0f 10 05 6c ab 03 00 	movups 0x3ab6c(%rip),%xmm0        # 44076 <_fini+0x6da>
    950a:	0f 11 00             	movups %xmm0,(%rax)
    950d:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
    9514:	48 c7 44 24 18 14 00 	movq   $0x14,0x18(%rsp)
    951b:	00 00
    951d:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
    9522:	48 c7 44 24 28 14 00 	movq   $0x14,0x28(%rsp)
    9529:	00 00
    952b:	48 8d 5c 24 18       	lea    0x18(%rsp),%rbx
    9530:	48 89 5c 24 08       	mov    %rbx,0x8(%rsp)
    9535:	48 8d 05 44 f7 ff ff 	lea    -0x8bc(%rip),%rax        # 8c80 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
    953c:	48 89 44 24 10       	mov    %rax,0x10(%rsp)
    9541:	48 8d 3d fd b8 03 00 	lea    0x3b8fd(%rip),%rdi        # 44e45 <anon.d98d5db9594a13d3af44af3bb7bfd0a9.81.llvm.14599618763864219946>
    9548:	48 8d 15 39 a8 04 00 	lea    0x4a839(%rip),%rdx        # 53d88 <__do_global_dtors_aux_fini_array_entry+0xe0>
    954f:	48 8d 74 24 08       	lea    0x8(%rsp),%rsi
    9554:	ff 15 2e c9 04 00    	call   *0x4c92e(%rip)        # 55e88 <_GLOBAL_OFFSET_TABLE_+0x6a8>
    955a:	0f 0b                	ud2
    955c:	48 8b 3b             	mov    (%rbx),%rdi
    955f:	48 8b 73 08          	mov    0x8(%rbx),%rsi
    9563:	e8 88 f5 ff ff       	call   8af0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2e3e6030272c8a95E>
    9568:	ff 15 62 c9 04 00    	call   *0x4c962(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    956e:	48 8b 3b             	mov    (%rbx),%rdi
    9571:	48 8b 73 08          	mov    0x8(%rbx),%rsi
    9575:	e8 76 f5 ff ff       	call   8af0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2e3e6030272c8a95E>
    957a:	ff 15 50 c9 04 00    	call   *0x4c950(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    9580:	ff 15 4a c9 04 00    	call   *0x4c94a(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>

0000000000009590 <storage_get_into_uninit>:
    9590:	53                   	push   %rbx
    9591:	48 83 ec 30          	sub    $0x30,%rsp
    9595:	48 85 ff             	test   %rdi,%rdi
    9598:	74 15                	je     95af <storage_get_into_uninit+0x1f>
    959a:	48 85 f6             	test   %rsi,%rsi
    959d:	0f 84 83 00 00 00    	je     9626 <storage_get_into_uninit+0x96>
    95a3:	ff 15 27 ca 04 00    	call   *0x4ca27(%rip)        # 55fd0 <_GLOBAL_OFFSET_TABLE_+0x7f0>
    95a9:	48 83 c4 30          	add    $0x30,%rsp
    95ad:	5b                   	pop    %rbx
    95ae:	c3                   	ret
    95af:	ff 15 b3 c8 04 00    	call   *0x4c8b3(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    95b5:	bf 14 00 00 00       	mov    $0x14,%edi
    95ba:	be 01 00 00 00       	mov    $0x1,%esi
    95bf:	ff 15 ab c8 04 00    	call   *0x4c8ab(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    95c5:	48 85 c0             	test   %rax,%rax
    95c8:	74 77                	je     9641 <storage_get_into_uninit+0xb1>
    95ca:	0f 10 05 b9 aa 03 00 	movups 0x3aab9(%rip),%xmm0        # 4408a <_fini+0x6ee>
    95d1:	0f 11 00             	movups %xmm0,(%rax)
    95d4:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
    95db:	48 c7 44 24 18 14 00 	movq   $0x14,0x18(%rsp)
    95e2:	00 00
    95e4:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
    95e9:	48 c7 44 24 28 14 00 	movq   $0x14,0x28(%rsp)
    95f0:	00 00
    95f2:	48 8d 5c 24 18       	lea    0x18(%rsp),%rbx
    95f7:	48 89 5c 24 08       	mov    %rbx,0x8(%rsp)
    95fc:	48 8d 05 7d f6 ff ff 	lea    -0x983(%rip),%rax        # 8c80 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
    9603:	48 89 44 24 10       	mov    %rax,0x10(%rsp)
    9608:	48 8d 3d 36 b8 03 00 	lea    0x3b836(%rip),%rdi        # 44e45 <anon.d98d5db9594a13d3af44af3bb7bfd0a9.81.llvm.14599618763864219946>
    960f:	48 8d 15 ba a7 04 00 	lea    0x4a7ba(%rip),%rdx        # 53dd0 <__do_global_dtors_aux_fini_array_entry+0x128>
    9616:	48 8d 74 24 08       	lea    0x8(%rsp),%rsi
    961b:	ff 15 67 c8 04 00    	call   *0x4c867(%rip)        # 55e88 <_GLOBAL_OFFSET_TABLE_+0x6a8>
    9621:	e9 84 00 00 00       	jmp    96aa <storage_get_into_uninit+0x11a>
    9626:	ff 15 3c c8 04 00    	call   *0x4c83c(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    962c:	bf 14 00 00 00       	mov    $0x14,%edi
    9631:	be 01 00 00 00       	mov    $0x1,%esi
    9636:	ff 15 34 c8 04 00    	call   *0x4c834(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    963c:	48 85 c0             	test   %rax,%rax
    963f:	75 12                	jne    9653 <storage_get_into_uninit+0xc3>
    9641:	bf 01 00 00 00       	mov    $0x1,%edi
    9646:	be 14 00 00 00       	mov    $0x14,%esi
    964b:	ff 15 bf c5 04 00    	call   *0x4c5bf(%rip)        # 55c10 <_GLOBAL_OFFSET_TABLE_+0x430>
    9651:	eb 57                	jmp    96aa <storage_get_into_uninit+0x11a>
    9653:	0f 10 05 1c aa 03 00 	movups 0x3aa1c(%rip),%xmm0        # 44076 <_fini+0x6da>
    965a:	0f 11 00             	movups %xmm0,(%rax)
    965d:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
    9664:	48 c7 44 24 18 14 00 	movq   $0x14,0x18(%rsp)
    966b:	00 00
    966d:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
    9672:	48 c7 44 24 28 14 00 	movq   $0x14,0x28(%rsp)
    9679:	00 00
    967b:	48 8d 5c 24 18       	lea    0x18(%rsp),%rbx
    9680:	48 89 5c 24 08       	mov    %rbx,0x8(%rsp)
    9685:	48 8d 05 f4 f5 ff ff 	lea    -0xa0c(%rip),%rax        # 8c80 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h10fc52f42f8df97dE>
    968c:	48 89 44 24 10       	mov    %rax,0x10(%rsp)
    9691:	48 8d 3d ad b7 03 00 	lea    0x3b7ad(%rip),%rdi        # 44e45 <anon.d98d5db9594a13d3af44af3bb7bfd0a9.81.llvm.14599618763864219946>
    9698:	48 8d 15 19 a7 04 00 	lea    0x4a719(%rip),%rdx        # 53db8 <__do_global_dtors_aux_fini_array_entry+0x110>
    969f:	48 8d 74 24 08       	lea    0x8(%rsp),%rsi
    96a4:	ff 15 de c7 04 00    	call   *0x4c7de(%rip)        # 55e88 <_GLOBAL_OFFSET_TABLE_+0x6a8>
    96aa:	0f 0b                	ud2
    96ac:	48 8b 3b             	mov    (%rbx),%rdi
    96af:	48 8b 73 08          	mov    0x8(%rbx),%rsi
    96b3:	e8 38 f4 ff ff       	call   8af0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2e3e6030272c8a95E>
    96b8:	ff 15 12 c8 04 00    	call   *0x4c812(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    96be:	48 8b 3b             	mov    (%rbx),%rdi
    96c1:	48 8b 73 08          	mov    0x8(%rbx),%rsi
    96c5:	e8 26 f4 ff ff       	call   8af0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2e3e6030272c8a95E>
    96ca:	ff 15 00 c8 04 00    	call   *0x4c800(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>
    96d0:	ff 15 fa c7 04 00    	call   *0x4c7fa(%rip)        # 55ed0 <_GLOBAL_OFFSET_TABLE_+0x6f0>

0000000000009e30 <string_drop>:
    9e30:	53                   	push   %rbx
    9e31:	48 85 ff             	test   %rdi,%rdi
    9e34:	74 31                	je     9e67 <string_drop+0x37>
    9e36:	48 8b 37             	mov    (%rdi),%rsi
    9e39:	48 85 f6             	test   %rsi,%rsi
    9e3c:	74 18                	je     9e56 <string_drop+0x26>
    9e3e:	48 8b 47 08          	mov    0x8(%rdi),%rax
    9e42:	ba 01 00 00 00       	mov    $0x1,%edx
    9e47:	48 89 fb             	mov    %rdi,%rbx
    9e4a:	48 89 c7             	mov    %rax,%rdi
    9e4d:	ff 15 bd bb 04 00    	call   *0x4bbbd(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    9e53:	48 89 df             	mov    %rbx,%rdi
    9e56:	be 18 00 00 00       	mov    $0x18,%esi
    9e5b:	ba 08 00 00 00       	mov    $0x8,%edx
    9e60:	5b                   	pop    %rbx
    9e61:	ff 25 a9 bb 04 00    	jmp    *0x4bba9(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    9e67:	5b                   	pop    %rbx
    9e68:	c3                   	ret

0000000000008ca0 <payload_drop>:
    8ca0:	53                   	push   %rbx
    8ca1:	48 85 ff             	test   %rdi,%rdi
    8ca4:	74 34                	je     8cda <payload_drop+0x3a>
    8ca6:	48 8b 5f 20          	mov    0x20(%rdi),%rbx
    8caa:	48 85 db             	test   %rbx,%rbx
    8cad:	74 2b                	je     8cda <payload_drop+0x3a>
    8caf:	48 8b 33             	mov    (%rbx),%rsi
    8cb2:	48 85 f6             	test   %rsi,%rsi
    8cb5:	74 0f                	je     8cc6 <payload_drop+0x26>
    8cb7:	48 8b 7b 08          	mov    0x8(%rbx),%rdi
    8cbb:	ba 01 00 00 00       	mov    $0x1,%edx
    8cc0:	ff 15 4a cd 04 00    	call   *0x4cd4a(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    8cc6:	be 18 00 00 00       	mov    $0x18,%esi
    8ccb:	ba 08 00 00 00       	mov    $0x8,%edx
    8cd0:	48 89 df             	mov    %rbx,%rdi
    8cd3:	5b                   	pop    %rbx
    8cd4:	ff 25 36 cd 04 00    	jmp    *0x4cd36(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    8cda:	5b                   	pop    %rbx
    8cdb:	c3                   	ret

000000000000a890 <_ZN13perftest_flat21storage_get_into_init17hd05438bc6c9b2f94E>:
    a890:	55                   	push   %rbp
    a891:	41 57                	push   %r15
    a893:	41 56                	push   %r14
    a895:	41 55                	push   %r13
    a897:	41 54                	push   %r12
    a899:	53                   	push   %rbx
    a89a:	48 83 ec 28          	sub    $0x28,%rsp
    a89e:	4c 8b 67 10          	mov    0x10(%rdi),%r12
    a8a2:	4d 85 e4             	test   %r12,%r12
    a8a5:	0f 84 c9 00 00 00    	je     a974 <_ZN13perftest_flat21storage_get_into_init17hd05438bc6c9b2f94E+0xe4>
    a8ab:	48 89 f3             	mov    %rsi,%rbx
    a8ae:	48 8b 47 08          	mov    0x8(%rdi),%rax
    a8b2:	4c 8b 28             	mov    (%rax),%r13
    a8b5:	8b 68 08             	mov    0x8(%rax),%ebp
    a8b8:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
    a8bd:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
    a8c3:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
    a8c7:	88 4c 24 07          	mov    %cl,0x7(%rsp)
    a8cb:	4c 8b 78 20          	mov    0x20(%rax),%r15
    a8cf:	4d 85 ff             	test   %r15,%r15
    a8d2:	74 4d                	je     a921 <_ZN13perftest_flat21storage_get_into_init17hd05438bc6c9b2f94E+0x91>
    a8d4:	ff 15 8e b5 04 00    	call   *0x4b58e(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    a8da:	bf 18 00 00 00       	mov    $0x18,%edi
    a8df:	be 08 00 00 00       	mov    $0x8,%esi
    a8e4:	ff 15 86 b5 04 00    	call   *0x4b586(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    a8ea:	48 85 c0             	test   %rax,%rax
    a8ed:	0f 84 96 00 00 00    	je     a989 <_ZN13perftest_flat21storage_get_into_init17hd05438bc6c9b2f94E+0xf9>
    a8f3:	49 89 c6             	mov    %rax,%r14
    a8f6:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
    a8fb:	4c 89 fe             	mov    %r15,%rsi
    a8fe:	ff 15 cc b3 04 00    	call   *0x4b3cc(%rip)        # 55cd0 <_GLOBAL_OFFSET_TABLE_+0x4f0>
    a904:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
    a909:	49 89 46 10          	mov    %rax,0x10(%r14)
    a90d:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
    a912:	41 0f 11 06          	movups %xmm0,(%r14)
    a916:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
    a91a:	4d 85 ff             	test   %r15,%r15
    a91d:	75 0e                	jne    a92d <_ZN13perftest_flat21storage_get_into_init17hd05438bc6c9b2f94E+0x9d>
    a91f:	eb 36                	jmp    a957 <_ZN13perftest_flat21storage_get_into_init17hd05438bc6c9b2f94E+0xc7>
    a921:	45 31 f6             	xor    %r14d,%r14d
    a924:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
    a928:	4d 85 ff             	test   %r15,%r15
    a92b:	74 2a                	je     a957 <_ZN13perftest_flat21storage_get_into_init17hd05438bc6c9b2f94E+0xc7>
    a92d:	49 8b 37             	mov    (%r15),%rsi
    a930:	48 85 f6             	test   %rsi,%rsi
    a933:	74 0f                	je     a944 <_ZN13perftest_flat21storage_get_into_init17hd05438bc6c9b2f94E+0xb4>
    a935:	49 8b 7f 08          	mov    0x8(%r15),%rdi
    a939:	ba 01 00 00 00       	mov    $0x1,%edx
    a93e:	ff 15 cc b0 04 00    	call   *0x4b0cc(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    a944:	be 18 00 00 00       	mov    $0x18,%esi
    a949:	ba 08 00 00 00       	mov    $0x8,%edx
    a94e:	4c 89 ff             	mov    %r15,%rdi
    a951:	ff 15 b9 b0 04 00    	call   *0x4b0b9(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    a957:	4c 89 2b             	mov    %r13,(%rbx)
    a95a:	89 6b 08             	mov    %ebp,0x8(%rbx)
    a95d:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
    a963:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
    a968:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
    a96d:	88 43 18             	mov    %al,0x18(%rbx)
    a970:	4c 89 73 20          	mov    %r14,0x20(%rbx)
    a974:	4d 85 e4             	test   %r12,%r12
    a977:	0f 95 c0             	setne  %al
    a97a:	48 83 c4 28          	add    $0x28,%rsp
    a97e:	5b                   	pop    %rbx
    a97f:	41 5c                	pop    %r12
    a981:	41 5d                	pop    %r13
    a983:	41 5e                	pop    %r14
    a985:	41 5f                	pop    %r15
    a987:	5d                   	pop    %rbp
    a988:	c3                   	ret
    a989:	bf 08 00 00 00       	mov    $0x8,%edi
    a98e:	be 18 00 00 00       	mov    $0x18,%esi
    a993:	ff 15 27 b0 04 00    	call   *0x4b027(%rip)        # 559c0 <_GLOBAL_OFFSET_TABLE_+0x1e0>
    a999:	48 89 c3             	mov    %rax,%rbx
    a99c:	be 18 00 00 00       	mov    $0x18,%esi
    a9a1:	ba 08 00 00 00       	mov    $0x8,%edx
    a9a6:	4c 89 f7             	mov    %r14,%rdi
    a9a9:	ff 15 61 b0 04 00    	call   *0x4b061(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    a9af:	48 89 df             	mov    %rbx,%rdi
    a9b2:	e8 89 a6 ff ff       	call   5040 <_Unwind_Resume@plt>

000000000000a9c0 <_ZN13perftest_flat23storage_get_into_uninit17ha04765479a73b33bE>:
    a9c0:	55                   	push   %rbp
    a9c1:	41 57                	push   %r15
    a9c3:	41 56                	push   %r14
    a9c5:	41 55                	push   %r13
    a9c7:	41 54                	push   %r12
    a9c9:	53                   	push   %rbx
    a9ca:	48 83 ec 28          	sub    $0x28,%rsp
    a9ce:	4c 8b 67 10          	mov    0x10(%rdi),%r12
    a9d2:	4d 85 e4             	test   %r12,%r12
    a9d5:	0f 84 89 00 00 00    	je     aa64 <_ZN13perftest_flat23storage_get_into_uninit17ha04765479a73b33bE+0xa4>
    a9db:	48 89 f3             	mov    %rsi,%rbx
    a9de:	48 8b 47 08          	mov    0x8(%rdi),%rax
    a9e2:	4c 8b 28             	mov    (%rax),%r13
    a9e5:	8b 68 08             	mov    0x8(%rax),%ebp
    a9e8:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
    a9ed:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
    a9f1:	88 4c 24 07          	mov    %cl,0x7(%rsp)
    a9f5:	4c 8b 78 20          	mov    0x20(%rax),%r15
    a9f9:	4d 85 ff             	test   %r15,%r15
    a9fc:	74 4c                	je     aa4a <_ZN13perftest_flat23storage_get_into_uninit17ha04765479a73b33bE+0x8a>
    a9fe:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
    aa04:	ff 15 5e b4 04 00    	call   *0x4b45e(%rip)        # 55e68 <_GLOBAL_OFFSET_TABLE_+0x688>
    aa0a:	bf 18 00 00 00       	mov    $0x18,%edi
    aa0f:	be 08 00 00 00       	mov    $0x8,%esi
    aa14:	ff 15 56 b4 04 00    	call   *0x4b456(%rip)        # 55e70 <_GLOBAL_OFFSET_TABLE_+0x690>
    aa1a:	48 85 c0             	test   %rax,%rax
    aa1d:	74 5a                	je     aa79 <_ZN13perftest_flat23storage_get_into_uninit17ha04765479a73b33bE+0xb9>
    aa1f:	49 89 c6             	mov    %rax,%r14
    aa22:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
    aa27:	4c 89 fe             	mov    %r15,%rsi
    aa2a:	ff 15 a0 b2 04 00    	call   *0x4b2a0(%rip)        # 55cd0 <_GLOBAL_OFFSET_TABLE_+0x4f0>
    aa30:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
    aa35:	49 89 46 10          	mov    %rax,0x10(%r14)
    aa39:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
    aa3e:	41 0f 11 06          	movups %xmm0,(%r14)
    aa42:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
    aa48:	eb 03                	jmp    aa4d <_ZN13perftest_flat23storage_get_into_uninit17ha04765479a73b33bE+0x8d>
    aa4a:	45 31 f6             	xor    %r14d,%r14d
    aa4d:	4c 89 2b             	mov    %r13,(%rbx)
    aa50:	89 6b 08             	mov    %ebp,0x8(%rbx)
    aa53:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
    aa58:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
    aa5d:	88 43 18             	mov    %al,0x18(%rbx)
    aa60:	4c 89 73 20          	mov    %r14,0x20(%rbx)
    aa64:	4d 85 e4             	test   %r12,%r12
    aa67:	0f 95 c0             	setne  %al
    aa6a:	48 83 c4 28          	add    $0x28,%rsp
    aa6e:	5b                   	pop    %rbx
    aa6f:	41 5c                	pop    %r12
    aa71:	41 5d                	pop    %r13
    aa73:	41 5e                	pop    %r14
    aa75:	41 5f                	pop    %r15
    aa77:	5d                   	pop    %rbp
    aa78:	c3                   	ret
    aa79:	bf 08 00 00 00       	mov    $0x8,%edi
    aa7e:	be 18 00 00 00       	mov    $0x18,%esi
    aa83:	ff 15 37 af 04 00    	call   *0x4af37(%rip)        # 559c0 <_GLOBAL_OFFSET_TABLE_+0x1e0>
    aa89:	48 89 c3             	mov    %rax,%rbx
    aa8c:	be 18 00 00 00       	mov    $0x18,%esi
    aa91:	ba 08 00 00 00       	mov    $0x8,%edx
    aa96:	4c 89 f7             	mov    %r14,%rdi
    aa99:	ff 15 71 af 04 00    	call   *0x4af71(%rip)        # 55a10 <_GLOBAL_OFFSET_TABLE_+0x230>
    aa9f:	48 89 df             	mov    %rbx,%rdi
    aaa2:	e8 99 a5 ff ff       	call   5040 <_Unwind_Resume@plt>
