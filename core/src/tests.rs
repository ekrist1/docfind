mod tests {
	use crate::Index;
	use crate::{Document, FsstStrVec, SortOrder};
	use crate::{build_index, search};

	// Helper function to create a document with minimal fields
	fn doc(title: &str, category: &str, href: &str, body: &str) -> Document {
		Document {
			title: title.to_string(),
			category: category.to_string(),
			href: href.to_string(),
			body: body.to_string(),
			keywords: None,
			date: None,
			pagetype: None,
		}
	}

	fn doc_with_keywords(
		title: &str,
		category: &str,
		href: &str,
		body: &str,
		keywords: Vec<&str>,
	) -> Document {
		Document {
			title: title.to_string(),
			category: category.to_string(),
			href: href.to_string(),
			body: body.to_string(),
			keywords: Some(keywords.iter().map(|s| s.to_string()).collect()),
			date: None,
			pagetype: None,
		}
	}

	fn doc_full(
		title: &str,
		category: &str,
		href: &str,
		body: &str,
		keywords: Option<Vec<&str>>,
		date: Option<i64>,
		pagetype: Option<&str>,
	) -> Document {
		Document {
			title: title.to_string(),
			category: category.to_string(),
			href: href.to_string(),
			body: body.to_string(),
			keywords: keywords.map(|kw| kw.iter().map(|s| s.to_string()).collect()),
			date,
			pagetype: pagetype.map(|s| s.to_string()),
		}
	}

	// ========================================================================
	// SECTION 1: Basic Sanity Tests - FsstStrVec
	// ========================================================================

	#[test]
	fn test_fsst_str_vec_basic() {
		let strings = vec!["hello", "world", "rust", "search"];
		let vec = FsstStrVec::from_strings(&strings);

		assert_eq!(vec.len(), 4);
		assert_eq!(vec.get(0), Some("hello".to_string()));
		assert_eq!(vec.get(1), Some("world".to_string()));
		assert_eq!(vec.get(2), Some("rust".to_string()));
		assert_eq!(vec.get(3), Some("search".to_string()));
	}

	#[test]
	fn test_fsst_str_vec_out_of_bounds() {
		let strings = vec!["hello", "world"];
		let vec = FsstStrVec::from_strings(&strings);

		assert_eq!(vec.get(5), None);
		assert_eq!(vec.get(100), None);
	}

	#[test]
	fn test_fsst_str_vec_empty() {
		let strings: Vec<&str> = vec![];
		let vec = FsstStrVec::from_strings(&strings);

		assert_eq!(vec.len(), 0);
		assert_eq!(vec.get(0), None);
	}

	#[test]
	fn test_fsst_str_vec_single_item() {
		let strings = vec!["solo"];
		let vec = FsstStrVec::from_strings(&strings);

		assert_eq!(vec.len(), 1);
		assert_eq!(vec.get(0), Some("solo".to_string()));
		assert_eq!(vec.get(1), None);
	}

	#[test]
	fn test_fsst_str_vec_long_strings() {
		let strings = vec![
			"This is a much longer string that should compress well with FSST",
			"Another long string with similar patterns and repeated words",
			"The third long string continues the pattern with more text",
		];
		let vec = FsstStrVec::from_strings(&strings);

		assert_eq!(vec.len(), 3);
		assert_eq!(vec.get(0), Some(strings[0].to_string()));
		assert_eq!(vec.get(1), Some(strings[1].to_string()));
		assert_eq!(vec.get(2), Some(strings[2].to_string()));
	}

	#[test]
	fn test_fsst_str_vec_unicode() {
		let strings = vec!["Hello 世界", "Rust 🦀", "Café ☕"];
		let vec = FsstStrVec::from_strings(&strings);

		assert_eq!(vec.len(), 3);
		assert_eq!(vec.get(0), Some("Hello 世界".to_string()));
		assert_eq!(vec.get(1), Some("Rust 🦀".to_string()));
		assert_eq!(vec.get(2), Some("Café ☕".to_string()));
	}

	// ========================================================================
	// SECTION 2: Document Structure Tests
	// ========================================================================

	#[test]
	fn test_document_creation() {
		let doc = Document {
			title: "Test Document".to_string(),
			category: "Test".to_string(),
			href: "/test".to_string(),
			body: "This is a test document body".to_string(),
			keywords: Some(vec!["test".to_string(), "document".to_string()]),
			date: Some(1700000000),
			pagetype: Some("article".to_string()),
		};

		assert_eq!(doc.title, "Test Document");
		assert_eq!(doc.category, "Test");
		assert_eq!(doc.href, "/test");
		assert_eq!(doc.body, "This is a test document body");
		assert_eq!(
			doc.keywords,
			Some(vec!["test".to_string(), "document".to_string()])
		);
		assert_eq!(doc.date, Some(1700000000));
		assert_eq!(doc.pagetype, Some("article".to_string()));
	}

	#[test]
	fn test_document_serialization() {
		let doc = Document {
			title: "Test".to_string(),
			category: "Category".to_string(),
			href: "/link".to_string(),
			body: "Body text".to_string(),
			keywords: Some(vec!["test".to_string(), "example".to_string()]),
			date: Some(1700000000),
			pagetype: Some("docs".to_string()),
		};

		let serialized = serde_json::to_string(&doc).unwrap();
		let deserialized: Document = serde_json::from_str(&serialized).unwrap();

		assert_eq!(doc.title, deserialized.title);
		assert_eq!(doc.category, deserialized.category);
		assert_eq!(doc.href, deserialized.href);
		assert_eq!(doc.body, deserialized.body);
		assert_eq!(doc.keywords, deserialized.keywords);
		assert_eq!(doc.date, deserialized.date);
		assert_eq!(doc.pagetype, deserialized.pagetype);
	}

	// ========================================================================
	// SECTION 3: Index Building Tests
	// ========================================================================

	#[test]
	fn test_build_index_simple() {
		let documents = vec![
			doc_with_keywords(
				"Rust Programming",
				"Documentation",
				"/docs/rust",
				"Learn Rust programming language",
				vec!["rust", "programming"],
			),
			doc_with_keywords(
				"Python Guide",
				"Documentation",
				"/docs/python",
				"Python is a versatile programming language",
				vec!["python", "guide"],
			),
		];

		let index = build_index(documents);
		assert!(index.is_ok());

		let index = index.unwrap();
		assert_eq!(index.document_strings.len(), 8);
	}

	#[test]
	fn test_build_index_empty() {
		let documents: Vec<Document> = vec![];
		let index = build_index(documents);
		assert!(index.is_ok());

		let index = index.unwrap();
		assert_eq!(index.document_strings.len(), 0);
	}

	#[test]
	fn test_build_index_single_document() {
		let documents = vec![doc_with_keywords(
			"Single Document",
			"Test",
			"/single",
			"This is the only document",
			vec!["single", "document"],
		)];

		let index = build_index(documents);
		assert!(index.is_ok());

		let index = index.unwrap();
		assert_eq!(index.document_strings.len(), 4);
	}

	#[test]
	fn test_build_index_duplicate_titles() {
		let documents = vec![
			doc_with_keywords(
				"Getting Started",
				"Guide",
				"/guide1",
				"First guide",
				vec!["getting", "started"],
			),
			doc_with_keywords(
				"Getting Started",
				"Tutorial",
				"/tutorial1",
				"First tutorial",
				vec!["getting", "started"],
			),
		];

		let index = build_index(documents);
		assert!(index.is_ok());
	}

	// ========================================================================
	// SECTION 4: Index Serialization Tests
	// ========================================================================

	#[test]
	fn test_index_serialization() {
		let documents = vec![doc_with_keywords(
			"Test Document",
			"Test",
			"/test",
			"This is a test document",
			vec!["test", "document"],
		)];

		let index = build_index(documents).unwrap();

		let buffer = index.to_bytes().unwrap();
		assert!(!buffer.is_empty());

		let deserialized = Index::from_bytes(&buffer);
		assert!(deserialized.is_ok());

		let deserialized_index = deserialized.unwrap();
		assert_eq!(
			deserialized_index.document_strings.len(),
			index.document_strings.len()
		);
	}

	#[test]
	fn test_index_serialization_roundtrip() {
		let documents = vec![
			doc_with_keywords(
				"Document One",
				"Category A",
				"/doc1",
				"Content for document one",
				vec!["document", "one"],
			),
			doc_with_keywords(
				"Document Two",
				"Category B",
				"/doc2",
				"Content for document two",
				vec!["document", "two"],
			),
		];

		let original_index = build_index(documents).unwrap();

		let buffer1 = original_index.to_bytes().unwrap();
		let index1 = Index::from_bytes(&buffer1).unwrap();

		let buffer2 = index1.to_bytes().unwrap();
		let index2 = Index::from_bytes(&buffer2).unwrap();

		assert_eq!(
			index2.document_strings.len(),
			original_index.document_strings.len()
		);
	}

	// ========================================================================
	// SECTION 5: Simple Search Tests
	// ========================================================================

	#[test]
	fn test_search_single_word() {
		let documents = vec![
			doc_with_keywords(
				"Rust Programming",
				"Documentation",
				"/docs/rust",
				"Learn Rust programming language",
				vec!["rust", "programming"],
			),
			doc_with_keywords(
				"Python Guide",
				"Documentation",
				"/docs/python",
				"Python is a versatile programming language",
				vec!["python", "guide"],
			),
		];

		let index = build_index(documents).unwrap();
		let results = search(&index, "Rust", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results.is_empty());
		assert_eq!(results[0].title, "Rust Programming");
		assert_eq!(results[0].href, "/docs/rust");
	}

	#[test]
	fn test_search_case_insensitive() {
		let documents = vec![doc_with_keywords(
			"JavaScript Tutorial",
			"Tutorials",
			"/tutorials/javascript",
			"Learn JavaScript programming",
			vec!["javascript", "tutorial"],
		)];

		let index = build_index(documents).unwrap();

		let results_lower =
			search(&index, "javascript", 10, SortOrder::Relevance, None, None).unwrap();
		let results_upper =
			search(&index, "JAVASCRIPT", 10, SortOrder::Relevance, None, None).unwrap();
		let results_mixed =
			search(&index, "JavaScript", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results_lower.is_empty());
		assert!(!results_upper.is_empty());
		assert!(!results_mixed.is_empty());

		assert_eq!(results_lower[0].href, "/tutorials/javascript");
		assert_eq!(results_upper[0].href, "/tutorials/javascript");
		assert_eq!(results_mixed[0].href, "/tutorials/javascript");
	}

	#[test]
	fn test_search_no_results() {
		let documents = vec![doc_with_keywords(
			"Rust Programming",
			"Documentation",
			"/docs/rust",
			"Learn Rust programming language",
			vec!["rust", "programming"],
		)];

		let index = build_index(documents).unwrap();
		let results =
			search(&index, "NonexistentKeyword", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(results.is_empty());
	}

	#[test]
	fn test_search_empty_query() {
		let documents = vec![doc_with_keywords(
			"Test Document",
			"Test",
			"/test",
			"Test content",
			vec!["test", "document"],
		)];

		let index = build_index(documents).unwrap();
		let results = search(&index, "", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(results.len() <= 1);
	}

	// ========================================================================
	// SECTION 6: Multi-word and Phrase Search Tests
	// ========================================================================

	#[test]
	fn test_search_multiple_words() {
		let documents = vec![
			doc_with_keywords(
				"VS Code Extensions",
				"Documentation",
				"/docs/extensions",
				"Learn how to create VS Code extensions with comprehensive guides",
				vec!["vs", "code", "extensions"],
			),
			doc_with_keywords(
				"VS Code Settings",
				"Documentation",
				"/docs/settings",
				"Configure your VS Code settings for optimal development experience",
				vec!["vs", "code", "settings"],
			),
			doc_with_keywords(
				"Python Guide",
				"Documentation",
				"/docs/python",
				"Python is a versatile programming language",
				vec!["python", "guide"],
			),
		];

		let index = build_index(documents).unwrap();
		let results = search(&index, "VS Code", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(results.len() >= 2);
		assert!(results.iter().any(|d| d.href == "/docs/extensions"));
		assert!(results.iter().any(|d| d.href == "/docs/settings"));
	}

	#[test]
	fn test_search_partial_word_match() {
		let documents = vec![doc_with_keywords(
			"Debugging in VS Code",
			"Documentation",
			"/docs/debugging",
			"Debug your applications with powerful debugging tools",
			vec!["debugging", "vs", "code"],
		)];

		let index = build_index(documents).unwrap();
		let results = search(&index, "debug", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results.is_empty());
	}

	// ========================================================================
	// SECTION 7: Ranking and Relevance Tests
	// ========================================================================

	#[test]
	fn test_search_title_match_ranks_higher() {
		let documents = vec![
			doc_with_keywords(
				"Python Tutorial",
				"Tutorials",
				"/tutorials/python",
				"Learn programming with this tutorial",
				vec!["python", "tutorial"],
			),
			doc_with_keywords(
				"Getting Started",
				"Documentation",
				"/docs/start",
				"This guide covers Python basics and advanced features",
				vec!["getting", "started"],
			),
		];

		let index = build_index(documents).unwrap();
		let results = search(&index, "Python", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results.is_empty());
		assert_eq!(results[0].href, "/tutorials/python");
	}

	#[test]
	fn test_search_multiple_keyword_matches() {
		let documents = vec![
			doc_with_keywords(
				"VS Code Debugging",
				"Documentation",
				"/docs/debugging",
				"Debug VS Code extensions",
				vec!["vs", "code", "debugging"],
			),
			doc_with_keywords(
				"VS Code Overview",
				"Documentation",
				"/docs/overview",
				"Introduction to the editor",
				vec!["vs", "code", "overview"],
			),
			doc_with_keywords(
				"Debugging Guide",
				"Tutorials",
				"/tutorials/debug",
				"General debugging techniques",
				vec!["debugging", "guide"],
			),
		];

		let index = build_index(documents).unwrap();
		let results =
			search(&index, "VS Code debugging", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results.is_empty());
		assert_eq!(results[0].href, "/docs/debugging");
	}

	#[test]
	fn test_search_max_results_limit() {
		let documents = vec![
			doc_with_keywords("Guide One", "Guides", "/guide1", "First guide", vec!["guide", "one"]),
			doc_with_keywords("Guide Two", "Guides", "/guide2", "Second guide", vec!["guide", "two"]),
			doc_with_keywords(
				"Guide Three",
				"Guides",
				"/guide3",
				"Third guide",
				vec!["guide", "three"],
			),
			doc_with_keywords(
				"Guide Four",
				"Guides",
				"/guide4",
				"Fourth guide",
				vec!["guide", "four"],
			),
		];

		let index = build_index(documents).unwrap();

		let results_2 = search(&index, "guide", 2, SortOrder::Relevance, None, None).unwrap();
		let results_3 = search(&index, "guide", 3, SortOrder::Relevance, None, None).unwrap();
		let results_10 = search(&index, "guide", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(results_2.len() <= 2);
		assert!(results_3.len() <= 3);
		assert!(results_10.len() <= 10);
	}

	// ========================================================================
	// SECTION 8: Complex Search Query Tests
	// ========================================================================

	#[test]
	fn test_search_technical_terms() {
		let documents = vec![
			doc_with_keywords(
				"TypeScript Configuration",
				"Documentation",
				"/docs/typescript",
				"Configure TypeScript with tsconfig.json for your project",
				vec!["typescript", "configuration"],
			),
			doc_with_keywords(
				"JavaScript Basics",
				"Tutorials",
				"/tutorials/javascript",
				"Learn JavaScript fundamentals",
				vec!["javascript", "basics"],
			),
			doc_with_keywords(
				"Language Support",
				"Documentation",
				"/docs/languages",
				"VS Code supports TypeScript, JavaScript, and many other languages",
				vec!["language", "support"],
			),
		];

		let index = build_index(documents).unwrap();
		let results = search(&index, "TypeScript", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results.is_empty());
		assert!(results.iter().any(|d| d.href == "/docs/typescript"));
	}

	#[test]
	fn test_search_with_special_characters() {
		let documents = vec![
			doc_with_keywords(
				"C++ Programming",
				"Documentation",
				"/docs/cpp",
				"Learn C++ programming language",
				vec!["c++", "programming"],
			),
			doc_with_keywords(
				"C# Guide",
				"Documentation",
				"/docs/csharp",
				"C# development with .NET",
				vec!["c#", "guide"],
			),
		];

		let index = build_index(documents).unwrap();
		let results_cpp = search(&index, "C++", 10, SortOrder::Relevance, None, None);
		let results_csharp = search(&index, "C#", 10, SortOrder::Relevance, None, None);

		assert!(results_cpp.is_ok());
		assert!(results_csharp.is_ok());
	}

	#[test]
	fn test_search_compound_keywords() {
		let documents = vec![
			doc_with_keywords(
				"Remote Development Setup",
				"Tutorials",
				"/tutorials/remote-dev",
				"Set up remote development environment for distributed teams",
				vec!["remote", "development", "setup"],
			),
			doc_with_keywords(
				"Development Environment",
				"Documentation",
				"/docs/environment",
				"Configure your local development environment",
				vec!["development", "environment"],
			),
			doc_with_keywords(
				"Remote Connections",
				"Documentation",
				"/docs/remote",
				"Connect to remote servers and containers",
				vec!["remote", "connections"],
			),
		];

		let index = build_index(documents).unwrap();
		let results =
			search(&index, "remote development", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results.is_empty());
		assert_eq!(results[0].href, "/tutorials/remote-dev");
	}

	#[test]
	fn test_search_with_stopwords() {
		let documents = vec![doc_with_keywords(
			"Getting Started with VS Code",
			"Tutorials",
			"/tutorials/start",
			"This is a guide to help you get started with the editor",
			vec!["getting", "started", "vs", "code"],
		)];

		let index = build_index(documents).unwrap();
		let results = search(
			&index,
			"getting started with vscode",
			10,
			SortOrder::Relevance,
			None,
			None,
		)
		.unwrap();

		assert!(!results.is_empty());
	}

	#[test]
	fn test_search_with_numbers() {
		let documents = vec![
			doc_with_keywords(
				"Node.js 18 Features",
				"Updates",
				"/updates/nodejs18",
				"New features in Node.js version 18 release",
				vec!["node.js", "18", "features"],
			),
			doc_with_keywords(
				"Node.js 16 Support",
				"Updates",
				"/updates/nodejs16",
				"Long-term support for Node.js 16",
				vec!["node.js", "16", "support"],
			),
		];

		let index = build_index(documents).unwrap();
		let results = search(&index, "nodejs 18", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results.is_empty());
		assert!(results.iter().any(|d| d.href.contains("nodejs18")));
	}

	#[test]
	fn test_search_long_query() {
		let documents = vec![
			doc_with_keywords(
				"Remote SSH Extension",
				"Extensions",
				"/extensions/remote-ssh",
				"Connect to remote servers via SSH and develop directly on remote machines",
				vec!["remote", "ssh", "extension"],
			),
			doc_with_keywords(
				"SSH Key Setup",
				"Documentation",
				"/docs/ssh-keys",
				"Configure SSH keys for secure remote connections",
				vec!["ssh", "key", "setup"],
			),
		];

		let index = build_index(documents).unwrap();
		let results = search(
			&index,
			"how do i connect to a remote server using ssh",
			10,
			SortOrder::Relevance,
			None,
			None,
		)
		.unwrap();

		assert!(!results.is_empty());
	}

	// ========================================================================
	// SECTION 9: Edge Cases and Stress Tests
	// ========================================================================

	#[test]
	fn test_search_many_documents() {
		let mut documents = Vec::new();
		for i in 0..100 {
			documents.push(doc_full(
				&format!("Document {}", i),
				&format!("Category {}", i % 10),
				&format!("/doc{}", i),
				&format!("This is document number {} with some content", i),
				Some(vec![&format!("document{}", i)]),
				None,
				None,
			));
		}

		documents.push(doc_with_keywords(
			"Special Search Target",
			"Test",
			"/special",
			"This document should be easy to find",
			vec!["special", "target"],
		));

		let index = build_index(documents).unwrap();
		let results =
			search(&index, "special target", 10, SortOrder::Relevance, None, None).unwrap();

		assert!(!results.is_empty());
		assert_eq!(results[0].href, "/special");
	}

	#[test]
	fn test_search_empty_fields() {
		let documents = vec![
			doc_with_keywords(
				"",
				"Empty Title",
				"/empty1",
				"This document has no title",
				vec!["empty"],
			),
			doc_with_keywords("Empty Body", "Test", "/empty2", "", vec!["empty", "body"]),
		];

		let index = build_index(documents);
		assert!(index.is_ok());

		let results =
			search(&index.unwrap(), "empty", 10, SortOrder::Relevance, None, None).unwrap();
		assert!(!results.is_empty());
	}

	#[test]
	fn test_search_whitespace_handling() {
		let documents = vec![doc_with_keywords(
			"Whitespace   Test",
			"Test",
			"/whitespace",
			"Multiple   spaces   between   words",
			vec!["whitespace", "test"],
		)];

		let index = build_index(documents).unwrap();
		let results = search(
			&index,
			"  whitespace  test  ",
			10,
			SortOrder::Relevance,
			None,
			None,
		)
		.unwrap();

		assert!(!results.is_empty());
	}

	#[test]
	fn test_search_with_typo() -> Result<(), Box<dyn std::error::Error>> {
		let document_strings = FsstStrVec::from_strings(&vec![
			"Document 1",
			"Docs",
			"/doc1",
			"This is the first document.",
			"Document 2",
			"Docs",
			"/doc2",
			"This is the second document.",
			"Document 3",
			"Docs",
			"/doc3",
			"This is the third document.",
		]);

		let keyword_to_documents: Vec<Vec<(usize, u8)>> = vec![
			vec![(1, 1)],
			vec![(0, 10), (2, 4)],
			vec![(0, 5), (1, 3)],
		];

		let mut fst_builder = fst::MapBuilder::memory();
		fst_builder.insert("language", 0).unwrap();
		fst_builder.insert("programming", 1).unwrap();
		fst_builder.insert("rust", 2).unwrap();
		let fst = fst_builder.into_inner()?;

		let index = Index {
			fst,
			document_strings,
			keyword_to_documents,
			dates: vec![0, 0, 0],
			categories: vec!["Docs".to_string(), "Docs".to_string(), "Docs".to_string()],
			pagetypes: vec![String::new(), String::new(), String::new()],
		};

		let results = search(&index, "lamguage", 10, SortOrder::Relevance, None, None)?;
		assert_eq!(results.len(), 1, "Expected 1 result for 'lamguage'");

		Ok(())
	}

	// ========================================================================
	// SECTION 10: Date Sorting Tests
	// ========================================================================

	#[test]
	fn test_search_sort_by_date_desc() {
		let documents = vec![
			doc_full(
				"Old Article",
				"News",
				"/old",
				"This is an old article about rust",
				Some(vec!["rust", "article"]),
				Some(1600000000), // older
				Some("article"),
			),
			doc_full(
				"New Article",
				"News",
				"/new",
				"This is a new article about rust",
				Some(vec!["rust", "article"]),
				Some(1700000000), // newer
				Some("article"),
			),
			doc_full(
				"Middle Article",
				"News",
				"/middle",
				"This is a middle article about rust",
				Some(vec!["rust", "article"]),
				Some(1650000000), // in between
				Some("article"),
			),
		];

		let index = build_index(documents).unwrap();
		let results = search(&index, "rust", 10, SortOrder::DateDesc, None, None).unwrap();

		assert_eq!(results.len(), 3);
		assert_eq!(results[0].href, "/new");
		assert_eq!(results[1].href, "/middle");
		assert_eq!(results[2].href, "/old");
	}

	#[test]
	fn test_search_sort_by_date_asc() {
		let documents = vec![
			doc_full(
				"Old Article",
				"News",
				"/old",
				"This is an old article about rust",
				Some(vec!["rust", "article"]),
				Some(1600000000),
				None,
			),
			doc_full(
				"New Article",
				"News",
				"/new",
				"This is a new article about rust",
				Some(vec!["rust", "article"]),
				Some(1700000000),
				None,
			),
		];

		let index = build_index(documents).unwrap();
		let results = search(&index, "rust", 10, SortOrder::DateAsc, None, None).unwrap();

		assert_eq!(results.len(), 2);
		assert_eq!(results[0].href, "/old");
		assert_eq!(results[1].href, "/new");
	}

	#[test]
	fn test_search_date_returned_in_results() {
		let documents = vec![doc_full(
			"Dated Article",
			"News",
			"/dated",
			"This article has a date",
			Some(vec!["dated", "article"]),
			Some(1700000000),
			Some("article"),
		)];

		let index = build_index(documents).unwrap();
		let results = search(&index, "dated", 10, SortOrder::Relevance, None, None).unwrap();

		assert_eq!(results.len(), 1);
		assert_eq!(results[0].date, Some(1700000000));
		assert_eq!(results[0].pagetype, Some("article".to_string()));
	}

	// ========================================================================
	// SECTION 11: Category Filtering Tests
	// ========================================================================

	#[test]
	fn test_search_filter_by_category() {
		let documents = vec![
			doc_with_keywords(
				"Rust Guide",
				"Documentation",
				"/docs/rust",
				"Learn Rust programming",
				vec!["rust", "guide"],
			),
			doc_with_keywords(
				"Rust Tutorial",
				"Tutorials",
				"/tutorials/rust",
				"Step-by-step Rust tutorial",
				vec!["rust", "tutorial"],
			),
			doc_with_keywords(
				"Rust News",
				"News",
				"/news/rust",
				"Latest Rust news",
				vec!["rust", "news"],
			),
		];

		let index = build_index(documents).unwrap();

		// Filter by Documentation category
		let results = search(
			&index,
			"rust",
			10,
			SortOrder::Relevance,
			Some("Documentation"),
			None,
		)
		.unwrap();
		assert_eq!(results.len(), 1);
		assert_eq!(results[0].href, "/docs/rust");

		// Filter by Tutorials category
		let results = search(
			&index,
			"rust",
			10,
			SortOrder::Relevance,
			Some("Tutorials"),
			None,
		)
		.unwrap();
		assert_eq!(results.len(), 1);
		assert_eq!(results[0].href, "/tutorials/rust");

		// No filter - should return all
		let results = search(&index, "rust", 10, SortOrder::Relevance, None, None).unwrap();
		assert_eq!(results.len(), 3);
	}

	#[test]
	fn test_search_filter_by_nonexistent_category() {
		let documents = vec![doc_with_keywords(
			"Rust Guide",
			"Documentation",
			"/docs/rust",
			"Learn Rust programming",
			vec!["rust"],
		)];

		let index = build_index(documents).unwrap();
		let results = search(
			&index,
			"rust",
			10,
			SortOrder::Relevance,
			Some("NonExistent"),
			None,
		)
		.unwrap();

		assert!(results.is_empty());
	}

	// ========================================================================
	// SECTION 12: Pagetype Filtering Tests
	// ========================================================================

	#[test]
	fn test_search_filter_by_pagetype() {
		let documents = vec![
			doc_full(
				"API Reference",
				"Documentation",
				"/api/docs",
				"API documentation for Rust",
				Some(vec!["rust", "api"]),
				None,
				Some("api"),
			),
			doc_full(
				"Getting Started",
				"Documentation",
				"/guides/start",
				"Get started with Rust",
				Some(vec!["rust", "guide"]),
				None,
				Some("guide"),
			),
			doc_full(
				"Rust Article",
				"Blog",
				"/blog/rust",
				"Article about Rust",
				Some(vec!["rust", "article"]),
				None,
				Some("article"),
			),
		];

		let index = build_index(documents).unwrap();

		// Filter by api pagetype
		let results =
			search(&index, "rust", 10, SortOrder::Relevance, None, Some("api")).unwrap();
		assert_eq!(results.len(), 1);
		assert_eq!(results[0].href, "/api/docs");

		// Filter by guide pagetype
		let results =
			search(&index, "rust", 10, SortOrder::Relevance, None, Some("guide")).unwrap();
		assert_eq!(results.len(), 1);
		assert_eq!(results[0].href, "/guides/start");
	}

	// ========================================================================
	// SECTION 13: Combined Filtering and Sorting Tests
	// ========================================================================

	#[test]
	fn test_search_combined_category_and_pagetype_filter() {
		let documents = vec![
			doc_full(
				"Doc API",
				"Documentation",
				"/doc-api",
				"Documentation API reference for Rust",
				Some(vec!["rust", "api"]),
				None,
				Some("api"),
			),
			doc_full(
				"Tutorial API",
				"Tutorials",
				"/tutorial-api",
				"Tutorial API reference for Rust",
				Some(vec!["rust", "api"]),
				None,
				Some("api"),
			),
			doc_full(
				"Doc Guide",
				"Documentation",
				"/doc-guide",
				"Documentation guide for Rust",
				Some(vec!["rust", "guide"]),
				None,
				Some("guide"),
			),
		];

		let index = build_index(documents).unwrap();

		// Filter by Documentation AND api pagetype
		let results = search(
			&index,
			"rust",
			10,
			SortOrder::Relevance,
			Some("Documentation"),
			Some("api"),
		)
		.unwrap();
		assert_eq!(results.len(), 1);
		assert_eq!(results[0].href, "/doc-api");
	}

	#[test]
	fn test_search_filter_with_date_sorting() {
		let documents = vec![
			doc_full(
				"Old Doc",
				"Documentation",
				"/old-doc",
				"Old documentation about Rust",
				Some(vec!["rust"]),
				Some(1600000000),
				None,
			),
			doc_full(
				"New Doc",
				"Documentation",
				"/new-doc",
				"New documentation about Rust",
				Some(vec!["rust"]),
				Some(1700000000),
				None,
			),
			doc_full(
				"Tutorial",
				"Tutorials",
				"/tutorial",
				"Tutorial about Rust",
				Some(vec!["rust"]),
				Some(1650000000),
				None,
			),
		];

		let index = build_index(documents).unwrap();

		// Filter by Documentation and sort by date desc
		let results = search(
			&index,
			"rust",
			10,
			SortOrder::DateDesc,
			Some("Documentation"),
			None,
		)
		.unwrap();

		assert_eq!(results.len(), 2);
		assert_eq!(results[0].href, "/new-doc");
		assert_eq!(results[1].href, "/old-doc");
	}
}
