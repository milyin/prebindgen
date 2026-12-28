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

0000000000013c40 <storage_get_into_init>:
   13c40:	53                   	push   %rbx
   13c41:	48 83 ec 30          	sub    $0x30,%rsp
   13c45:	48 85 ff             	test   %rdi,%rdi
   13c48:	74 15                	je     13c5f <storage_get_into_init+0x1f>
   13c4a:	48 85 f6             	test   %rsi,%rsi
   13c4d:	0f 84 83 00 00 00    	je     13cd6 <storage_get_into_init+0x96>
   13c53:	ff 15 77 db 03 00    	call   *0x3db77(%rip)        # 517d0 <_DYNAMIC+0x280>
   13c59:	48 83 c4 30          	add    $0x30,%rsp
   13c5d:	5b                   	pop    %rbx
   13c5e:	c3                   	ret
   13c5f:	ff 15 1b db 03 00    	call   *0x3db1b(%rip)        # 51780 <_DYNAMIC+0x230>
   13c65:	bf 14 00 00 00       	mov    $0x14,%edi
   13c6a:	be 01 00 00 00       	mov    $0x1,%esi
   13c6f:	ff 15 13 db 03 00    	call   *0x3db13(%rip)        # 51788 <_DYNAMIC+0x238>
   13c75:	48 85 c0             	test   %rax,%rax
   13c78:	74 77                	je     13cf1 <storage_get_into_init+0xb1>
   13c7a:	0f 10 05 39 39 ff ff 	movups -0xc6c7(%rip),%xmm0        # 75ba <GCC_except_table386+0xa2>
   13c81:	0f 11 00             	movups %xmm0,(%rax)
   13c84:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
   13c8b:	48 c7 44 24 18 14 00 	movq   $0x14,0x18(%rsp)
   13c92:	00 00
   13c94:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   13c99:	48 c7 44 24 28 14 00 	movq   $0x14,0x28(%rsp)
   13ca0:	00 00
   13ca2:	48 8d 5c 24 18       	lea    0x18(%rsp),%rbx
   13ca7:	48 89 5c 24 08       	mov    %rbx,0x8(%rsp)
   13cac:	48 8d 05 cd f7 ff ff 	lea    -0x833(%rip),%rax        # 13480 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h9d11f1d81b352ac8E>
   13cb3:	48 89 44 24 10       	mov    %rax,0x10(%rsp)
   13cb8:	48 8d 3d dc 3d ff ff 	lea    -0xc224(%rip),%rdi        # 7a9b <GCC_except_table386+0x583>
   13cbf:	48 8d 15 52 c1 03 00 	lea    0x3c152(%rip),%rdx        # 4fe18 <__frame_dummy_init_array_entry+0xf8>
   13cc6:	48 8d 74 24 08       	lea    0x8(%rsp),%rsi
   13ccb:	ff 15 df da 03 00    	call   *0x3dadf(%rip)        # 517b0 <_DYNAMIC+0x260>
   13cd1:	e9 84 00 00 00       	jmp    13d5a <storage_get_into_init+0x11a>
   13cd6:	ff 15 a4 da 03 00    	call   *0x3daa4(%rip)        # 51780 <_DYNAMIC+0x230>
   13cdc:	bf 14 00 00 00       	mov    $0x14,%edi
   13ce1:	be 01 00 00 00       	mov    $0x1,%esi
   13ce6:	ff 15 9c da 03 00    	call   *0x3da9c(%rip)        # 51788 <_DYNAMIC+0x238>
   13cec:	48 85 c0             	test   %rax,%rax
   13cef:	75 12                	jne    13d03 <storage_get_into_init+0xc3>
   13cf1:	bf 01 00 00 00       	mov    $0x1,%edi
   13cf6:	be 14 00 00 00       	mov    $0x14,%esi
   13cfb:	ff 15 b7 da 03 00    	call   *0x3dab7(%rip)        # 517b8 <_DYNAMIC+0x268>
   13d01:	eb 57                	jmp    13d5a <storage_get_into_init+0x11a>
   13d03:	0f 10 05 9c 38 ff ff 	movups -0xc764(%rip),%xmm0        # 75a6 <GCC_except_table386+0x8e>
   13d0a:	0f 11 00             	movups %xmm0,(%rax)
   13d0d:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
   13d14:	48 c7 44 24 18 14 00 	movq   $0x14,0x18(%rsp)
   13d1b:	00 00
   13d1d:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   13d22:	48 c7 44 24 28 14 00 	movq   $0x14,0x28(%rsp)
   13d29:	00 00
   13d2b:	48 8d 5c 24 18       	lea    0x18(%rsp),%rbx
   13d30:	48 89 5c 24 08       	mov    %rbx,0x8(%rsp)
   13d35:	48 8d 05 44 f7 ff ff 	lea    -0x8bc(%rip),%rax        # 13480 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h9d11f1d81b352ac8E>
   13d3c:	48 89 44 24 10       	mov    %rax,0x10(%rsp)
   13d41:	48 8d 3d 53 3d ff ff 	lea    -0xc2ad(%rip),%rdi        # 7a9b <GCC_except_table386+0x583>
   13d48:	48 8d 15 b1 c0 03 00 	lea    0x3c0b1(%rip),%rdx        # 4fe00 <__frame_dummy_init_array_entry+0xe0>
   13d4f:	48 8d 74 24 08       	lea    0x8(%rsp),%rsi
   13d54:	ff 15 56 da 03 00    	call   *0x3da56(%rip)        # 517b0 <_DYNAMIC+0x260>
   13d5a:	0f 0b                	ud2
   13d5c:	48 8b 3b             	mov    (%rbx),%rdi
   13d5f:	48 8b 73 08          	mov    0x8(%rbx),%rsi
   13d63:	e8 88 f5 ff ff       	call   132f0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2525ce09477aaeefE>
   13d68:	ff 15 0a da 03 00    	call   *0x3da0a(%rip)        # 51778 <_DYNAMIC+0x228>
   13d6e:	48 8b 3b             	mov    (%rbx),%rdi
   13d71:	48 8b 73 08          	mov    0x8(%rbx),%rsi
   13d75:	e8 76 f5 ff ff       	call   132f0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2525ce09477aaeefE>
   13d7a:	ff 15 f8 d9 03 00    	call   *0x3d9f8(%rip)        # 51778 <_DYNAMIC+0x228>
   13d80:	ff 15 f2 d9 03 00    	call   *0x3d9f2(%rip)        # 51778 <_DYNAMIC+0x228>

0000000000013d90 <storage_get_into_uninit>:
   13d90:	53                   	push   %rbx
   13d91:	48 83 ec 30          	sub    $0x30,%rsp
   13d95:	48 85 ff             	test   %rdi,%rdi
   13d98:	74 15                	je     13daf <storage_get_into_uninit+0x1f>
   13d9a:	48 85 f6             	test   %rsi,%rsi
   13d9d:	0f 84 83 00 00 00    	je     13e26 <storage_get_into_uninit+0x96>
   13da3:	ff 15 2f da 03 00    	call   *0x3da2f(%rip)        # 517d8 <_DYNAMIC+0x288>
   13da9:	48 83 c4 30          	add    $0x30,%rsp
   13dad:	5b                   	pop    %rbx
   13dae:	c3                   	ret
   13daf:	ff 15 cb d9 03 00    	call   *0x3d9cb(%rip)        # 51780 <_DYNAMIC+0x230>
   13db5:	bf 14 00 00 00       	mov    $0x14,%edi
   13dba:	be 01 00 00 00       	mov    $0x1,%esi
   13dbf:	ff 15 c3 d9 03 00    	call   *0x3d9c3(%rip)        # 51788 <_DYNAMIC+0x238>
   13dc5:	48 85 c0             	test   %rax,%rax
   13dc8:	74 77                	je     13e41 <storage_get_into_uninit+0xb1>
   13dca:	0f 10 05 e9 37 ff ff 	movups -0xc817(%rip),%xmm0        # 75ba <GCC_except_table386+0xa2>
   13dd1:	0f 11 00             	movups %xmm0,(%rax)
   13dd4:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
   13ddb:	48 c7 44 24 18 14 00 	movq   $0x14,0x18(%rsp)
   13de2:	00 00
   13de4:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   13de9:	48 c7 44 24 28 14 00 	movq   $0x14,0x28(%rsp)
   13df0:	00 00
   13df2:	48 8d 5c 24 18       	lea    0x18(%rsp),%rbx
   13df7:	48 89 5c 24 08       	mov    %rbx,0x8(%rsp)
   13dfc:	48 8d 05 7d f6 ff ff 	lea    -0x983(%rip),%rax        # 13480 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h9d11f1d81b352ac8E>
   13e03:	48 89 44 24 10       	mov    %rax,0x10(%rsp)
   13e08:	48 8d 3d 8c 3c ff ff 	lea    -0xc374(%rip),%rdi        # 7a9b <GCC_except_table386+0x583>
   13e0f:	48 8d 15 32 c0 03 00 	lea    0x3c032(%rip),%rdx        # 4fe48 <__frame_dummy_init_array_entry+0x128>
   13e16:	48 8d 74 24 08       	lea    0x8(%rsp),%rsi
   13e1b:	ff 15 8f d9 03 00    	call   *0x3d98f(%rip)        # 517b0 <_DYNAMIC+0x260>
   13e21:	e9 84 00 00 00       	jmp    13eaa <storage_get_into_uninit+0x11a>
   13e26:	ff 15 54 d9 03 00    	call   *0x3d954(%rip)        # 51780 <_DYNAMIC+0x230>
   13e2c:	bf 14 00 00 00       	mov    $0x14,%edi
   13e31:	be 01 00 00 00       	mov    $0x1,%esi
   13e36:	ff 15 4c d9 03 00    	call   *0x3d94c(%rip)        # 51788 <_DYNAMIC+0x238>
   13e3c:	48 85 c0             	test   %rax,%rax
   13e3f:	75 12                	jne    13e53 <storage_get_into_uninit+0xc3>
   13e41:	bf 01 00 00 00       	mov    $0x1,%edi
   13e46:	be 14 00 00 00       	mov    $0x14,%esi
   13e4b:	ff 15 67 d9 03 00    	call   *0x3d967(%rip)        # 517b8 <_DYNAMIC+0x268>
   13e51:	eb 57                	jmp    13eaa <storage_get_into_uninit+0x11a>
   13e53:	0f 10 05 4c 37 ff ff 	movups -0xc8b4(%rip),%xmm0        # 75a6 <GCC_except_table386+0x8e>
   13e5a:	0f 11 00             	movups %xmm0,(%rax)
   13e5d:	c7 40 10 6e 74 65 72 	movl   $0x7265746e,0x10(%rax)
   13e64:	48 c7 44 24 18 14 00 	movq   $0x14,0x18(%rsp)
   13e6b:	00 00
   13e6d:	48 89 44 24 20       	mov    %rax,0x20(%rsp)
   13e72:	48 c7 44 24 28 14 00 	movq   $0x14,0x28(%rsp)
   13e79:	00 00
   13e7b:	48 8d 5c 24 18       	lea    0x18(%rsp),%rbx
   13e80:	48 89 5c 24 08       	mov    %rbx,0x8(%rsp)
   13e85:	48 8d 05 f4 f5 ff ff 	lea    -0xa0c(%rip),%rax        # 13480 <_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17h9d11f1d81b352ac8E>
   13e8c:	48 89 44 24 10       	mov    %rax,0x10(%rsp)
   13e91:	48 8d 3d 03 3c ff ff 	lea    -0xc3fd(%rip),%rdi        # 7a9b <GCC_except_table386+0x583>
   13e98:	48 8d 15 91 bf 03 00 	lea    0x3bf91(%rip),%rdx        # 4fe30 <__frame_dummy_init_array_entry+0x110>
   13e9f:	48 8d 74 24 08       	lea    0x8(%rsp),%rsi
   13ea4:	ff 15 06 d9 03 00    	call   *0x3d906(%rip)        # 517b0 <_DYNAMIC+0x260>
   13eaa:	0f 0b                	ud2
   13eac:	48 8b 3b             	mov    (%rbx),%rdi
   13eaf:	48 8b 73 08          	mov    0x8(%rbx),%rsi
   13eb3:	e8 38 f4 ff ff       	call   132f0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2525ce09477aaeefE>
   13eb8:	ff 15 ba d8 03 00    	call   *0x3d8ba(%rip)        # 51778 <_DYNAMIC+0x228>
   13ebe:	48 8b 3b             	mov    (%rbx),%rdi
   13ec1:	48 8b 73 08          	mov    0x8(%rbx),%rsi
   13ec5:	e8 26 f4 ff ff       	call   132f0 <_ZN4core3ptr42drop_in_place$LT$alloc..string..String$GT$17h2525ce09477aaeefE>
   13eca:	ff 15 a8 d8 03 00    	call   *0x3d8a8(%rip)        # 51778 <_DYNAMIC+0x228>
   13ed0:	ff 15 a2 d8 03 00    	call   *0x3d8a2(%rip)        # 51778 <_DYNAMIC+0x228>

0000000000014630 <string_drop>:
   14630:	53                   	push   %rbx
   14631:	48 85 ff             	test   %rdi,%rdi
   14634:	74 31                	je     14667 <string_drop+0x37>
   14636:	48 8b 37             	mov    (%rdi),%rsi
   14639:	48 85 f6             	test   %rsi,%rsi
   1463c:	74 18                	je     14656 <string_drop+0x26>
   1463e:	48 8b 47 08          	mov    0x8(%rdi),%rax
   14642:	ba 01 00 00 00       	mov    $0x1,%edx
   14647:	48 89 fb             	mov    %rdi,%rbx
   1464a:	48 89 c7             	mov    %rax,%rdi
   1464d:	ff 15 15 d1 03 00    	call   *0x3d115(%rip)        # 51768 <_DYNAMIC+0x218>
   14653:	48 89 df             	mov    %rbx,%rdi
   14656:	be 18 00 00 00       	mov    $0x18,%esi
   1465b:	ba 08 00 00 00       	mov    $0x8,%edx
   14660:	5b                   	pop    %rbx
   14661:	ff 25 01 d1 03 00    	jmp    *0x3d101(%rip)        # 51768 <_DYNAMIC+0x218>
   14667:	5b                   	pop    %rbx
   14668:	c3                   	ret

00000000000134a0 <payload_drop>:
   134a0:	53                   	push   %rbx
   134a1:	48 85 ff             	test   %rdi,%rdi
   134a4:	74 34                	je     134da <payload_drop+0x3a>
   134a6:	48 8b 5f 20          	mov    0x20(%rdi),%rbx
   134aa:	48 85 db             	test   %rbx,%rbx
   134ad:	74 2b                	je     134da <payload_drop+0x3a>
   134af:	48 8b 33             	mov    (%rbx),%rsi
   134b2:	48 85 f6             	test   %rsi,%rsi
   134b5:	74 0f                	je     134c6 <payload_drop+0x26>
   134b7:	48 8b 7b 08          	mov    0x8(%rbx),%rdi
   134bb:	ba 01 00 00 00       	mov    $0x1,%edx
   134c0:	ff 15 a2 e2 03 00    	call   *0x3e2a2(%rip)        # 51768 <_DYNAMIC+0x218>
   134c6:	be 18 00 00 00       	mov    $0x18,%esi
   134cb:	ba 08 00 00 00       	mov    $0x8,%edx
   134d0:	48 89 df             	mov    %rbx,%rdi
   134d3:	5b                   	pop    %rbx
   134d4:	ff 25 8e e2 03 00    	jmp    *0x3e28e(%rip)        # 51768 <_DYNAMIC+0x218>
   134da:	5b                   	pop    %rbx
   134db:	c3                   	ret

0000000000015090 <_ZN13perftest_flat21storage_get_into_init17hdd6abfb4e0fa6572E>:
   15090:	55                   	push   %rbp
   15091:	41 57                	push   %r15
   15093:	41 56                	push   %r14
   15095:	41 55                	push   %r13
   15097:	41 54                	push   %r12
   15099:	53                   	push   %rbx
   1509a:	48 83 ec 28          	sub    $0x28,%rsp
   1509e:	4c 8b 67 10          	mov    0x10(%rdi),%r12
   150a2:	4d 85 e4             	test   %r12,%r12
   150a5:	0f 84 c9 00 00 00    	je     15174 <_ZN13perftest_flat21storage_get_into_init17hdd6abfb4e0fa6572E+0xe4>
   150ab:	48 89 f3             	mov    %rsi,%rbx
   150ae:	48 8b 47 08          	mov    0x8(%rdi),%rax
   150b2:	4c 8b 28             	mov    (%rax),%r13
   150b5:	8b 68 08             	mov    0x8(%rax),%ebp
   150b8:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
   150bd:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
   150c3:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
   150c7:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   150cb:	4c 8b 78 20          	mov    0x20(%rax),%r15
   150cf:	4d 85 ff             	test   %r15,%r15
   150d2:	74 4d                	je     15121 <_ZN13perftest_flat21storage_get_into_init17hdd6abfb4e0fa6572E+0x91>
   150d4:	ff 15 a6 c6 03 00    	call   *0x3c6a6(%rip)        # 51780 <_DYNAMIC+0x230>
   150da:	bf 18 00 00 00       	mov    $0x18,%edi
   150df:	be 08 00 00 00       	mov    $0x8,%esi
   150e4:	ff 15 9e c6 03 00    	call   *0x3c69e(%rip)        # 51788 <_DYNAMIC+0x238>
   150ea:	48 85 c0             	test   %rax,%rax
   150ed:	0f 84 96 00 00 00    	je     15189 <_ZN13perftest_flat21storage_get_into_init17hdd6abfb4e0fa6572E+0xf9>
   150f3:	49 89 c6             	mov    %rax,%r14
   150f6:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
   150fb:	4c 89 fe             	mov    %r15,%rsi
   150fe:	ff 15 44 c7 03 00    	call   *0x3c744(%rip)        # 51848 <_DYNAMIC+0x2f8>
   15104:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   15109:	49 89 46 10          	mov    %rax,0x10(%r14)
   1510d:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
   15112:	41 0f 11 06          	movups %xmm0,(%r14)
   15116:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
   1511a:	4d 85 ff             	test   %r15,%r15
   1511d:	75 0e                	jne    1512d <_ZN13perftest_flat21storage_get_into_init17hdd6abfb4e0fa6572E+0x9d>
   1511f:	eb 36                	jmp    15157 <_ZN13perftest_flat21storage_get_into_init17hdd6abfb4e0fa6572E+0xc7>
   15121:	45 31 f6             	xor    %r14d,%r14d
   15124:	4c 8b 7b 20          	mov    0x20(%rbx),%r15
   15128:	4d 85 ff             	test   %r15,%r15
   1512b:	74 2a                	je     15157 <_ZN13perftest_flat21storage_get_into_init17hdd6abfb4e0fa6572E+0xc7>
   1512d:	49 8b 37             	mov    (%r15),%rsi
   15130:	48 85 f6             	test   %rsi,%rsi
   15133:	74 0f                	je     15144 <_ZN13perftest_flat21storage_get_into_init17hdd6abfb4e0fa6572E+0xb4>
   15135:	49 8b 7f 08          	mov    0x8(%r15),%rdi
   15139:	ba 01 00 00 00       	mov    $0x1,%edx
   1513e:	ff 15 24 c6 03 00    	call   *0x3c624(%rip)        # 51768 <_DYNAMIC+0x218>
   15144:	be 18 00 00 00       	mov    $0x18,%esi
   15149:	ba 08 00 00 00       	mov    $0x8,%edx
   1514e:	4c 89 ff             	mov    %r15,%rdi
   15151:	ff 15 11 c6 03 00    	call   *0x3c611(%rip)        # 51768 <_DYNAMIC+0x218>
   15157:	4c 89 2b             	mov    %r13,(%rbx)
   1515a:	89 6b 08             	mov    %ebp,0x8(%rbx)
   1515d:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
   15163:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
   15168:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
   1516d:	88 43 18             	mov    %al,0x18(%rbx)
   15170:	4c 89 73 20          	mov    %r14,0x20(%rbx)
   15174:	4d 85 e4             	test   %r12,%r12
   15177:	0f 95 c0             	setne  %al
   1517a:	48 83 c4 28          	add    $0x28,%rsp
   1517e:	5b                   	pop    %rbx
   1517f:	41 5c                	pop    %r12
   15181:	41 5d                	pop    %r13
   15183:	41 5e                	pop    %r14
   15185:	41 5f                	pop    %r15
   15187:	5d                   	pop    %rbp
   15188:	c3                   	ret
   15189:	bf 08 00 00 00       	mov    $0x8,%edi
   1518e:	be 18 00 00 00       	mov    $0x18,%esi
   15193:	ff 15 f7 c5 03 00    	call   *0x3c5f7(%rip)        # 51790 <_DYNAMIC+0x240>
   15199:	48 89 c3             	mov    %rax,%rbx
   1519c:	be 18 00 00 00       	mov    $0x18,%esi
   151a1:	ba 08 00 00 00       	mov    $0x8,%edx
   151a6:	4c 89 f7             	mov    %r14,%rdi
   151a9:	ff 15 b9 c5 03 00    	call   *0x3c5b9(%rip)        # 51768 <_DYNAMIC+0x218>
   151af:	48 89 df             	mov    %rbx,%rdi
   151b2:	e8 19 9b 03 00       	call   4ecd0 <_Unwind_Resume@plt>

00000000000151c0 <_ZN13perftest_flat23storage_get_into_uninit17hc60b5156a7ce123fE>:
   151c0:	55                   	push   %rbp
   151c1:	41 57                	push   %r15
   151c3:	41 56                	push   %r14
   151c5:	41 55                	push   %r13
   151c7:	41 54                	push   %r12
   151c9:	53                   	push   %rbx
   151ca:	48 83 ec 28          	sub    $0x28,%rsp
   151ce:	4c 8b 67 10          	mov    0x10(%rdi),%r12
   151d2:	4d 85 e4             	test   %r12,%r12
   151d5:	0f 84 89 00 00 00    	je     15264 <_ZN13perftest_flat23storage_get_into_uninit17hc60b5156a7ce123fE+0xa4>
   151db:	48 89 f3             	mov    %rsi,%rbx
   151de:	48 8b 47 08          	mov    0x8(%rdi),%rax
   151e2:	4c 8b 28             	mov    (%rax),%r13
   151e5:	8b 68 08             	mov    0x8(%rax),%ebp
   151e8:	f2 0f 10 40 10       	movsd  0x10(%rax),%xmm0
   151ed:	0f b6 48 18          	movzbl 0x18(%rax),%ecx
   151f1:	88 4c 24 07          	mov    %cl,0x7(%rsp)
   151f5:	4c 8b 78 20          	mov    0x20(%rax),%r15
   151f9:	4d 85 ff             	test   %r15,%r15
   151fc:	74 4c                	je     1524a <_ZN13perftest_flat23storage_get_into_uninit17hc60b5156a7ce123fE+0x8a>
   151fe:	f2 0f 11 44 24 08    	movsd  %xmm0,0x8(%rsp)
   15204:	ff 15 76 c5 03 00    	call   *0x3c576(%rip)        # 51780 <_DYNAMIC+0x230>
   1520a:	bf 18 00 00 00       	mov    $0x18,%edi
   1520f:	be 08 00 00 00       	mov    $0x8,%esi
   15214:	ff 15 6e c5 03 00    	call   *0x3c56e(%rip)        # 51788 <_DYNAMIC+0x238>
   1521a:	48 85 c0             	test   %rax,%rax
   1521d:	74 5a                	je     15279 <_ZN13perftest_flat23storage_get_into_uninit17hc60b5156a7ce123fE+0xb9>
   1521f:	49 89 c6             	mov    %rax,%r14
   15222:	48 8d 7c 24 10       	lea    0x10(%rsp),%rdi
   15227:	4c 89 fe             	mov    %r15,%rsi
   1522a:	ff 15 18 c6 03 00    	call   *0x3c618(%rip)        # 51848 <_DYNAMIC+0x2f8>
   15230:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   15235:	49 89 46 10          	mov    %rax,0x10(%r14)
   15239:	0f 10 44 24 10       	movups 0x10(%rsp),%xmm0
   1523e:	41 0f 11 06          	movups %xmm0,(%r14)
   15242:	f2 0f 10 44 24 08    	movsd  0x8(%rsp),%xmm0
   15248:	eb 03                	jmp    1524d <_ZN13perftest_flat23storage_get_into_uninit17hc60b5156a7ce123fE+0x8d>
   1524a:	45 31 f6             	xor    %r14d,%r14d
   1524d:	4c 89 2b             	mov    %r13,(%rbx)
   15250:	89 6b 08             	mov    %ebp,0x8(%rbx)
   15253:	f2 0f 11 43 10       	movsd  %xmm0,0x10(%rbx)
   15258:	0f b6 44 24 07       	movzbl 0x7(%rsp),%eax
   1525d:	88 43 18             	mov    %al,0x18(%rbx)
   15260:	4c 89 73 20          	mov    %r14,0x20(%rbx)
   15264:	4d 85 e4             	test   %r12,%r12
   15267:	0f 95 c0             	setne  %al
   1526a:	48 83 c4 28          	add    $0x28,%rsp
   1526e:	5b                   	pop    %rbx
   1526f:	41 5c                	pop    %r12
   15271:	41 5d                	pop    %r13
   15273:	41 5e                	pop    %r14
   15275:	41 5f                	pop    %r15
   15277:	5d                   	pop    %rbp
   15278:	c3                   	ret
   15279:	bf 08 00 00 00       	mov    $0x8,%edi
   1527e:	be 18 00 00 00       	mov    $0x18,%esi
   15283:	ff 15 07 c5 03 00    	call   *0x3c507(%rip)        # 51790 <_DYNAMIC+0x240>
   15289:	48 89 c3             	mov    %rax,%rbx
   1528c:	be 18 00 00 00       	mov    $0x18,%esi
   15291:	ba 08 00 00 00       	mov    $0x8,%edx
   15296:	4c 89 f7             	mov    %r14,%rdi
   15299:	ff 15 c9 c4 03 00    	call   *0x3c4c9(%rip)        # 51768 <_DYNAMIC+0x218>
   1529f:	48 89 df             	mov    %rbx,%rdi
   152a2:	e8 29 9a 03 00       	call   4ecd0 <_Unwind_Resume@plt>
