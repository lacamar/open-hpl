/*
 * Regression tests for hpl::cString (HPL2/core/sources/system/String.cpp).
 *
 * This is one of the most heavily used utility classes in the engine - every
 * resource loader, config file, and save-game field goes through its file
 * path helpers and string<->value conversions - yet it had zero test
 * coverage before this file. These are plain, dependency-free checks (no
 * GL/SDL/game-data needed), same pattern as PhysicsNewtonTests.cpp.
 */

#include <cstdio>
#include <cstdlib>
#include <cwchar>
#include <filesystem>
#include <fstream>
#include <unistd.h>

#include "math/MathTypes.h"
#include "system/String.h"
#include "resources/Resources.h"
#include "resources/FileSearcher.h"
#include "resources/ResourceBase.h"
#include "resources/ResourceManager.h"
#include "resources/ResourceLoaderHandler.h"
#include "resources/XmlDocument.h"
#include "resources/ConfigFile.h"
#include "impl/XmlDocumentTiny.h"
#include "graphics/Color.h"

using namespace hpl;

static int gFailures = 0;

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			std::fprintf(stderr, "FAILED: %s (%s:%d)\n", #cond, __FILE__, __LINE__); \
			++gFailures; \
		} \
	} while (0)

#define CHECK_EQ_STR(actual, expected) \
	do { \
		tString sActual = (actual); \
		tString sExpected = (expected); \
		if (sActual != sExpected) { \
			std::fprintf(stderr, "FAILED: %s == %s, got \"%s\", expected \"%s\" (%s:%d)\n", \
				#actual, #expected, sActual.c_str(), sExpected.c_str(), __FILE__, __LINE__); \
			++gFailures; \
		} \
	} while (0)

//-----------------------------------------------------------------------

static void TestFileExtensions()
{
	CHECK_EQ_STR(cString::GetFileExt("archive.tar.gz"), "gz");
	CHECK_EQ_STR(cString::GetFileExt("noext"), "");
	CHECK_EQ_STR(cString::GetFileExt("/path/to/file.DAE"), "DAE");

	CHECK_EQ_STR(cString::SetFileExt("test.exe", "txt"), "test.txt");
	CHECK_EQ_STR(cString::SetFileExt("test.exe", ".txt"), "test.txt"); // leading dot accepted too
	CHECK_EQ_STR(cString::SetFileExt("test", "txt"), "test.txt");
	CHECK_EQ_STR(cString::SetFileExt("test.exe", ""), "test"); // empty ext strips it
}

//-----------------------------------------------------------------------

static void TestFileNameAndPath()
{
	CHECK_EQ_STR(cString::GetFileName("/a/b/c.txt"), "c.txt");
	CHECK_EQ_STR(cString::GetFileName("c.txt"), "c.txt");
	CHECK_EQ_STR(cString::GetFileName("C:\\a\\b\\c.txt"), "c.txt"); // backslash also handled

	CHECK_EQ_STR(cString::GetFilePath("/a/b/c.txt"), "/a/b/");
	CHECK_EQ_STR(cString::GetFilePath("c.txt"), ""); // no slash but has a dot -> empty path
	// Known quirk: GetFilePath only looks for a slash *after* first confirming
	// the string contains a '.' anywhere - a path with no extension at all
	// (even one with slashes) falls through to returning the whole input
	// unchanged rather than the directory part. Locking in current behavior
	// so a future accidental "fix" here doesn't silently change callers.
	CHECK_EQ_STR(cString::GetFilePath("a/b/noext"), "a/b/noext");
}

//-----------------------------------------------------------------------

static void TestSlashHelpers()
{
	CHECK_EQ_STR(cString::AddSlashAtEnd("foo"), "foo/");
	CHECK_EQ_STR(cString::AddSlashAtEnd("foo/"), "foo/");
	CHECK_EQ_STR(cString::AddSlashAtEnd(""), "");

	CHECK_EQ_STR(cString::RemoveSlashAtEnd("foo/"), "foo");
	CHECK_EQ_STR(cString::RemoveSlashAtEnd("foo"), "foo");
	CHECK_EQ_STR(cString::RemoveSlashAtEnd(""), "");
}

//-----------------------------------------------------------------------

static void TestRelativePath()
{
	// Diverges at "c" vs "x": back up two (to shared "a/b/"), then descend
	// into the target's remaining "c/file.txt/".
	CHECK_EQ_STR(cString::GetRelativePath("/a/b/c/file.txt", "/a/b/x/y"), "../../c/file.txt/");

	// No common prefix at all ("a" vs "z" differ immediately) -> just the
	// original path back, per the "no different partitions" early-out.
	CHECK_EQ_STR(cString::GetRelativePath("a/b", "z/y"), "a/b");
}

//-----------------------------------------------------------------------

static void TestNumericConversions()
{
	CHECK(cString::ToInt(NULL, 42) == 42);
	CHECK(cString::ToInt("7", 0) == 7);
	CHECK(cString::ToInt("-3", 0) == -3);

	CHECK(cString::ToFloat(NULL, 1.5f) == 1.5f);
	CHECK(cString::ToFloat("2.5", 0.0f) == 2.5f);

	CHECK(cString::ToBool(NULL, true) == true);
	CHECK(cString::ToBool("true", false) == true);
	CHECK(cString::ToBool("True", false) == true); // case-insensitive
	CHECK(cString::ToBool("false", true) == false);
	CHECK(cString::ToBool("garbage", true) == false); // anything but "true" -> false, not the default

	CHECK_EQ_STR(cString::ToString(5, 3), "005");
	CHECK_EQ_STR(cString::ToString(1.5f, 2, true), "1.5");
	CHECK_EQ_STR(cString::ToString(1.0f, 2, true), "1");
	CHECK_EQ_STR(cString::ToString(1.0f, 2, false), "1.00");
}

//-----------------------------------------------------------------------

static void TestVecParsing()
{
	tIntVec vInts;
	cString::GetIntVec("1, 2,3\n4", vInts, NULL);
	CHECK(vInts.size() == 4);
	if (vInts.size() == 4)
	{
		CHECK(vInts[0] == 1);
		CHECK(vInts[1] == 2);
		CHECK(vInts[2] == 3);
		CHECK(vInts[3] == 4);
	}

	const cVector3f vDefault(-1, -1, -1);
	cVector3f vResult = cString::ToVector3f("1.5 2.5 3.5", vDefault);
	CHECK(vResult == cVector3f(1.5f, 2.5f, 3.5f));

	// Wrong element count -> falls back to the caller's default rather than
	// guessing/truncating.
	cVector3f vBad = cString::ToVector3f("1.5 2.5", vDefault);
	CHECK(vBad == vDefault);
}

// Verified against the official SOMA's GetEntityArray.
static void TestMatchesWildcard()
{
	CHECK(cString::MatchesWildcard("*shutter_door*Hydroponics", "shutter_door_5_Hydroponics"));
	CHECK(cString::MatchesWildcard("*shutter_door*Hydroponics", "shutter_door_5_Hydroponics_1"));
	CHECK(cString::MatchesWildcard("*door_5_Hydro", "shutter_door_5_Hydroponics_1"));
	CHECK(cString::MatchesWildcard("*_lockdown*BioMech", "biomech_door1panel_1_lockdown_BioMech"));
	CHECK(!cString::MatchesWildcard("Biomech*", "biomech_door"));
	CHECK(!cString::MatchesWildcard("shutter_door_5*o*o", "shutter_door_5_Hydroponics"));
	CHECK(!cString::MatchesWildcard("door*", "shutter_door"));
	CHECK(cString::MatchesWildcard("*", "x"));
	CHECK(cString::MatchesWildcard("abc", "abc"));
	CHECK(!cString::MatchesWildcard("abc", "abcd"));
}

//-----------------------------------------------------------------------

static void TestXmlTree()
{
	cXmlDocumentTiny doc("Root");
	doc.SetAttribute("zeta", "1.5");
	doc.SetAttribute("alpha", "first value past the small string size");
	doc.SetAttribute("alpha", "replaced");
	doc.SetAttribute("num", "-7");
	doc.SetAttribute("flag", "TRUE");
	doc.SetAttribute("v2", "1 2.5");
	doc.SetAttribute("v3", "1 2 3");
	doc.SetAttribute("color", "0.25 0.5 0.75 1");
	cXmlElement *pFirst = doc.CreateChildElement("Child");
	cXmlElement *pSecond = doc.CreateChildElement("Other");
	pSecond->CreateChildElement("Leaf")->SetAttribute("k", "v");

	CHECK(doc.ToElement() == &doc);
	CHECK(doc.GetFirstElement() == pFirst);
	CHECK(doc.GetFirstElement("Other") == pSecond);
	CHECK(doc.GetFirstElement("Missing") == NULL);
	CHECK(pFirst->GetFirstElement() == NULL);
	CHECK(doc.GetAttribute("missing") == NULL);
	CHECK_EQ_STR(doc.GetAttributeString("alpha"), "replaced");
	CHECK_EQ_STR(doc.GetAttributeString("missing", "a long default string past sso"), "a long default string past sso");
	CHECK(doc.GetAttributeFloat("zeta", 0) == 1.5f);
	CHECK(doc.GetAttributeInt("num", 0) == -7);
	CHECK(doc.GetAttributeInt("missing", 9) == 9);
	CHECK(doc.GetAttributeBool("flag", false));
	CHECK(doc.GetAttributeVector2f("v2", 0) == cVector2f(1, 2.5f));
	CHECK(doc.GetAttributeVector2f("v3", cVector2f(7, 8)) == cVector2f(7, 8));
	CHECK(doc.GetAttributeVector3f("v3", 0) == cVector3f(1, 2, 3));
	CHECK(doc.GetAttributeColor("color", cColor(9, 9)) == cColor(0.25f, 0.5f, 0.75f, 1));
	CHECK(doc.GetAttributeColor("v3", cColor(9, 9)) == cColor(9, 9));

	tString sKeys;
	for(auto &attr : *doc.GetAttributeMap()) sKeys += attr.first + ";";
	CHECK_EQ_STR(sKeys, "alpha;color;flag;num;v2;v3;zeta;");

	tString sXml;
	doc.SaveToString(&sXml);
	cXmlDocumentTiny loaded("Stale");
	loaded.CreateChildElement("Gone");
	CHECK(loaded.CreateFromString(sXml));
	CHECK_EQ_STR(loaded.GetValue(), "Root");
	CHECK(loaded.GetFirstElement("Gone") == NULL);
	CHECK(loaded.GetAttributeMap()->size() == 7);
	CHECK(loaded.GetFirstElement() != NULL && loaded.GetFirstElement()->GetValue() == "Child");
	cXmlElement *pOther = loaded.GetFirstElement("Other");
	CHECK(pOther != NULL && pOther->GetFirstElement("Leaf") != NULL);
	if(pOther && pOther->GetFirstElement("Leaf")) CHECK_EQ_STR(pOther->GetFirstElement("Leaf")->GetAttributeString("k"), "v");

	tString sAgain;
	loaded.SaveToString(&sAgain);
	CHECK_EQ_STR(sAgain, sXml.c_str());

	loaded.DestroyChildren();
	CHECK(loaded.GetFirstElement() == NULL);
	CHECK(!loaded.GetChildIterator().HasNext());
}

static void TestResourceVars()
{
	cResourceVarsObject vars;
	vars.AddVarBool("b", true);
	vars.AddVarInt("i", -7);
	vars.AddVarFloat("f", 1.5f);
	vars.AddVarVector2f("v2", cVector2f(1, 2.5f));
	vars.AddVarVector3f("v3", cVector3f(1, 2, 3));
	vars.AddVarColor("c", cColor(0.25f, 0.5f, 0.75f, 1));
	vars.AddVarString("s", "x y");
	vars.SetUserVariable("u", "4");

	CHECK(vars.GetVarBool("b", false));
	CHECK(vars.GetVarInt("i", 0) == -7);
	CHECK(vars.GetVarFloat("f", 0) == 1.5f);
	CHECK(vars.GetVarInt("u", 0) == 4);
	CHECK_EQ_STR(vars.GetVarString("v2"), "1.000000   2.500000");
	CHECK_EQ_STR(vars.GetVarString("s"), "x y");
	CHECK(vars.GetVarVector2f("v2", 0) == cVector2f(1, 2.5f));
	CHECK(vars.GetVarVector3f("v3", 0) == cVector3f(1, 2, 3));
	CHECK(vars.GetVarColor("c", cColor(9, 9)) == cColor(0.25f, 0.5f, 0.75f, 1));

	CHECK(vars.GetVarVector2f("v3", cVector2f(7, 8)) == cVector2f(7, 8));
	CHECK(vars.GetVarVector3f("missing", cVector3f(4, 5, 6)) == cVector3f(4, 5, 6));
	CHECK(vars.GetVarColor("s", cColor(0.1f, 0.2f, 0.3f, 0.4f)) == cColor(0.1f, 0.2f, 0.3f, 0.4f));
	CHECK(vars.GetVarInt("missing", 9) == 9);
	CHECK(vars.GetVarFloat("missing", 2.5f) == 2.5f);
	CHECK(!vars.GetVarBool("missing", false));
	CHECK_EQ_STR(vars.GetVarString("missing", "a long default string past sso"), "a long default string past sso");

	CHECK(vars.GetUserVariable("missing") == NULL);
	tString *pUser = vars.GetUserVariable("u");
	CHECK(pUser != NULL && *pUser == "4");

	cResourceVarsObject copy(vars);
	vars.SetUserVariable("u", "5");
	CHECK(copy.GetVarInt("u", 0) == 4);
	copy = vars;
	cResourceVarsObject &self = copy;
	copy = self;
	CHECK(copy.GetVarInt("u", 0) == 5);

	cXmlElement root("Vars", NULL);
	cXmlElement *pFirst = root.CreateChildElement("Var");
	pFirst->SetAttribute("Name", "long_name_beyond_small_string");
	pFirst->SetAttribute("Value", "first");
	cXmlElement *pSecond = root.CreateChildElement("Var");
	pSecond->SetAttribute("Name", "long_name_beyond_small_string");
	pSecond->SetAttribute("Value", "second");
	root.CreateChildElement("Var")->SetAttribute("Value", "noname");
	copy.LoadVariables(&root);
	CHECK_EQ_STR(copy.GetVarString("long_name_beyond_small_string"), "first");
	CHECK_EQ_STR(copy.GetVarString(""), "noname");
	CHECK(copy.GetUserVariable("u") == NULL);
}

class cTestResource : public iResourceBase
{
public:
	cTestResource(const tString& asName, const tWString& asFullPath, unsigned long alPrio) : iResourceBase(asName, asFullPath, alPrio) {}
	bool Reload() override { return false; }
	void Unload() override {}
	void Destroy() override {}
};

static tString gsLogged;

static void CaptureLog(eLogOutputType, const char* apMessage)
{
	gsLogged += apMessage;
}

static tString DestroyedLog(const tString& asName, bool abGlobal, bool abOwn)
{
	gsLogged.clear();
	iResourceBase::SetLogCreateAndDelete(abGlobal);
	iResourceBase *pResource = new cTestResource(asName, _W(""), 0);
	pResource->SetLogDestruction(abOwn);
	delete pResource;
	iResourceBase::SetLogCreateAndDelete(false);
	return gsLogged;
}

static void TestResourceBase()
{
	const tString sLongName = "textures/a_name_beyond_the_small_string.dds";
	const tWString sLongPath = _W("/games/a path beyond the small string/\u00e6.dds");

	unsigned long lBefore = (unsigned long)time(NULL);
	cTestResource resource(sLongName, sLongPath, 7);
	CHECK_EQ_STR(resource.GetName(), sLongName);
	CHECK(resource.GetFullPath() == sLongPath);
	CHECK(resource.GetPrio() == 7);
	CHECK(resource.GetHandle() == 0);
	CHECK(resource.GetSize() == 0);
	CHECK(resource.GetTime() >= lBefore);
	CHECK(!resource.HasUsers());

	resource.IncUserCount();
	resource.IncUserCount();
	resource.DecUserCount();
	CHECK(resource.GetUserCount() == 1);

	resource.SetFullPath(_W("a.dds"));
	CHECK(resource.GetFullPath() == _W("a.dds"));
	resource.SetFullPath(resource.GetFullPath());
	CHECK(resource.GetFullPath() == _W("a.dds"));
	resource.SetFullPath(sLongPath);
	CHECK(resource.GetFullPath() == sLongPath);

	SetLogFile(_W("/dev/null"));
	SetLogMessageCallback(CaptureLog);
	CHECK_EQ_STR(DestroyedLog(sLongName, true, true), "  Destroyed resource '" + sLongName + "'\n");
	CHECK_EQ_STR(DestroyedLog("a", true, true), "  Destroyed resource 'a'\n");
	CHECK_EQ_STR(DestroyedLog("a", true, false), "");
	CHECK_EQ_STR(DestroyedLog("a", false, true), "");
	SetLogMessageCallback(NULL);
}

static int gDestroyed, gUnloadedLoaders;

class cTestManager : public iResourceManager
{
public:
	cTestManager() : iResourceManager(NULL, NULL, NULL) {}
	void Destroy(iResourceBase* apResource) override { gDestroyed += apResource == NULL ? 100 : 1; }
	void Unload(iResourceBase*) override {}
	const OhplH3Ops& Ops() { return *H3Ops(); }
	void Insert(iResourceBase* apResource) { m_mapResources.insert(1, apResource); }
	void Erase(iResourceBase* apResource) { m_mapResources.erase(1, apResource); }
protected:
	void* H3Create(OhplH3Create &aCreate) override { return &aCreate; }
	int64_t H3Call(int alWhat, void*, int64_t alArg) override { return alWhat * 1000 + alArg; }
	void H3Text(int alWhat, void*, const OhplH3WStr &aPath, void (*apSink)(void*, const uint8_t*, size_t), void *apCtx) override
	{
		tString sText = std::to_string(alWhat) + ":" + std::to_string(aPath.n);
		apSink(apCtx, reinterpret_cast<const uint8_t*>(sText.data()), sText.size());
	}
};

static int gLoadTicks;

static void TestResourceManagerDispatch()
{
	const char *pDump = "ohpl_mgr_dump.txt";
	std::remove(pDump);
	setenv("OHPL_RS_MGRDUMP", pDump, 1);
	{
		cTestManager manager;
		const OhplH3Ops &ops = manager.Ops();
		OhplH3Create create{};
		CHECK(ops.create(ops.ctx, &create) == &create);
		CHECK(ops.call(ops.ctx, 7, NULL, 5) == 7005);
		CHECK(ops.call(ops.ctx, OHPL_H3C_DESTROY_VIRTUAL, NULL, 0) == 0);
		CHECK(gDestroyed == 100);
		tString sText;
		ops.text(ops.ctx, 3, NULL, OhplH3WStr{NULL, 4}, [](void *c, const uint8_t *p, size_t n){ static_cast<tString*>(c)->assign(reinterpret_cast<const char*>(p), n); }, &sText);
		CHECK(sText == "3:4");
		CHECK(manager.GetResourceBaseIterator().HasNext() == false);
		cTestResource resource("zed", _W("/z"), 0);
		resource.IncUserCount();
		OhplH3Info info{};
		ops.info(ops.ctx, static_cast<iResourceBase*>(&resource), &info);
		CHECK(tString(reinterpret_cast<const char*>(info.name.p), info.name.n) == "zed");
		CHECK(tWString(reinterpret_cast<const wchar_t*>(info.path.p), info.path.n) == _W("/z"));
		CHECK(info.meta == resource.GetMeta());
		ops.destroy(ops.ctx, static_cast<iResourceBase*>(new cTestResource("gone", _W(""), 0)));
		iResourceManager::mpLoadTickCallback = [] { ++gLoadTicks; };
		ops.load_done(ops.ctx, reinterpret_cast<const uint8_t*>("m"), 1, 2);
		iResourceManager::mpLoadTickCallback = NULL;
		CHECK(gLoadTicks == 1);
		manager.Insert(&resource);
		manager.DumpState("one");
		manager.Erase(&resource);
		manager.DestroyAll();
	}
	unsetenv("OHPL_RS_MGRDUMP");
	std::ifstream dump(pDump);
	tString sLine;
	std::getline(dump, sLine);
	CHECK(sLine == "one 12cTestManager 1");
	std::getline(dump, sLine);
	CHECK(sLine == "  zed\t1");
	std::getline(dump, sLine);
	CHECK(sLine == "all 12cTestManager 0");
	std::remove(pDump);
}

class cTestLoader : public iResourceLoader
{
public:
	~cTestLoader() { ++gUnloadedLoaders; }
};

class cTestHandler : public iResourceLoaderHandler
{
protected:
	void SetupLoader(iResourceLoader *apLoader) override { apLoader->AddSupportedExtension("late"); }
	void* H4Call(int alWhat, void *apLoader, const OhplH3WStr &aFile, int64_t alArg, void *apArg) override
	{
		return alWhat == 6 && aFile.n == 3 && alArg == 9 ? apLoader : apArg;
	}
public:
	void* Call(void *apLoader) { return mHOps.call(mHOps.ctx, 6, apLoader, OhplH3WStr{NULL, 3}, 9, NULL); }
};

static void TestResourceLoaderHandler()
{
	{
		cTestHandler handler;
		cTestLoader *pLoader = new cTestLoader();
		pLoader->AddSupportedExtension("early");
		handler.AddLoader(pLoader);
		CHECK((*handler.GetSupportedTypes() == tStringVec{"early", "late"}));
		CHECK(handler.Call(pLoader) == pLoader);
	}
	CHECK(gUnloadedLoaders == 1);
}

static void TestFileSearcher()
{
	namespace fs = std::filesystem;
	tString sTemplate = (fs::temp_directory_path() / "ohpl-searcher-XXXXXX").string();
	CHECK(mkdtemp(sTemplate.data()) != NULL);
	const fs::path root = fs::canonical(sTemplate);
	const fs::path later = root / "later";
	const fs::path data = root / "data";
	for(const fs::path& file : {data / "Top.txt", data / "top.png", data / "one/dup.txt", data / "two/dup.txt", data / "two/\u00e6.txt", later / "late.txt"})
	{
		fs::create_directories(file.parent_path());
		std::ofstream(file) << "x";
	}

	{
		cFileSearcher searcher;
		CHECK(searcher.GetFilePath("top.txt") == _W(""));

		searcher.AddDirectory(data.wstring(), "*.txt", false);
		CHECK(searcher.GetFilePath("dup.txt") == _W(""));
		searcher.AddDirectory(data.wstring(), "*.txt", true);

		const tWString& sTop = searcher.GetFilePath("TOP.txt");
		const tWString* pTop = &sTop;
		CHECK(sTop == (data / "Top.txt").wstring());
		CHECK(std::wcslen(sTop.c_str()) == sTop.size());
		CHECK(searcher.GetFilePath("top.png") == _W(""));
		CHECK(searcher.GetFilePath(cString::To8Char(_W("\u00e6.txt"))) == (data / "two/\u00e6.txt").wstring());

		int lEqual = -99;
		CHECK(searcher.GetFilePath("top.txt", &lEqual) == sTop);
		CHECK(lEqual == -99);
		CHECK(searcher.GetFilePath("one/dup.txt", &lEqual) == (data / "one/dup.txt").wstring());
		CHECK(lEqual == 1);
		CHECK(searcher.GetFilePath("data\\two/dup.txt", &lEqual) == (data / "two/dup.txt").wstring());
		CHECK(lEqual == 2);
		CHECK(searcher.GetFilePath("missing.txt", &lEqual) == _W(""));
		CHECK(lEqual == 0);

		for(int i = 0; i < 100; ++i) std::ofstream(later / ("fill" + std::to_string(i) + ".txt")) << "x";
		searcher.AddDirectory(later.wstring(), "*.txt", true);
		CHECK(searcher.GetFilePath("late.txt") == (later / "late.txt").wstring());
		CHECK(&searcher.GetFilePath("top.txt") == pTop);
		CHECK(sTop == (data / "Top.txt").wstring());

		const tWString sCopy = sTop;
		searcher.ClearDirectories();
		CHECK(searcher.GetFilePath("top.txt") == _W(""));
		CHECK(sCopy == (data / "Top.txt").wstring());
		searcher.AddDirectory(later.wstring(), "*.txt", false);
		CHECK(searcher.GetFilePath("late.txt") == (later / "late.txt").wstring());
	}
	fs::remove_all(root);
}

static tString gsHookLog;

static void RecordConfigRead(const tWString& asFile, const tString& asLevel, const tString& asName, const char *asVal)
{
	gsHookLog += asLevel + "." + asName + "=" + (asVal ? asVal : "<null>") + ";";
}

static void TestConfigAndXmlFiles()
{
	namespace fs = std::filesystem;
	fs::path root = fs::temp_directory_path() / ("ohpl-config-" + std::to_string(getpid()));
	fs::create_directories(root / "alt");
	tWString sFile = (root / "main.cfg").wstring();
	{
		cConfigFile config(sFile);
		CHECK(config.Load() == false);
		config.SetString("L", "text", "a long string value past the small string size");
		config.SetInt("L", "int", -7);
		config.SetFloat("L", "float", 1.5f);
		config.SetBool("L", "bool", true);
		config.SetVector2f("V", "v2f", cVector2f(1, 2.5f));
		config.SetVector3f("V", "v3f", cVector3f(1, 2, 3));
		config.SetVector2l("V", "v2l", cVector2l(4, -5));
		config.SetVector3l("V", "v3l", cVector3l(6, 7, 8));
		config.SetString("V", "color", "0.25 0.5 0.75 1");
		CHECK(config.Save());
		config.SetUseCRC(true);
		config.SetFileLocation((root / "main.bin").wstring());
		CHECK(config.Save());
		config.SetFileLocation((root / "no_dir" / "x.cfg").wstring());
		CHECK(config.Save() == false);
	}
	for(bool bCrc : {false, true})
	{
		cConfigFile config((root / (bCrc ? "main.bin" : "main.cfg")).wstring());
		config.SetUseCRC(bCrc);
		CHECK(config.Load());
		CHECK_EQ_STR(config.GetString("L", "text", "d"), "a long string value past the small string size");
		CHECK_EQ_STR(config.GetString("L", "none", "a default past the small string size"), "a default past the small string size");
		CHECK(config.GetStringW("L", "text", L"d") == L"a long string value past the small string size");
		CHECK(config.GetStringW("L", "none", L"wide default") == L"wide default");
		CHECK(config.GetInt("L", "int", 0) == -7 && config.GetInt("L", "none", 9) == 9);
		CHECK(config.GetFloat("L", "float", 0) == 1.5f && config.GetFloat("L", "none", 2) == 2);
		CHECK(config.GetBool("L", "bool", false) && config.GetBool("L", "none", true));
		CHECK(config.GetVector2f("V", "v2f", 0) == cVector2f(1, 2.5f));
		CHECK(config.GetVector3f("V", "v3f", 0) == cVector3f(1, 2, 3));
		CHECK(config.GetVector2l("V", "v2l", 0) == cVector2l(4, -5));
		CHECK(config.GetVector3l("V", "v3l", 0) == cVector3l(6, 7, 8));
		CHECK(config.GetVector3l("V", "v2l", cVector3l(9, 9, 9)) == cVector3l(9, 9, 9));
		CHECK(config.GetColor("V", "color", cColor(9, 9)) == cColor(0.25f, 0.5f, 0.75f, 1));
		CHECK(config.GetColor("V", "v3f", cColor(9, 9)) == cColor(9, 9));
		gsHookLog.clear();
		gpConfigReadHook = RecordConfigRead;
		config.GetInt("L", "int", 0);
		config.GetInt("L", "none", 0);
		gpConfigReadHook = NULL;
		CHECK_EQ_STR(gsHookLog, "L.int=-7;L.none=<null>;");
	}
	{
		std::ofstream(root / "alt" / "main.cfg") << "<L int=\"3\"/>";
		cConfigFile alt(L"main.cfg", (root / "alt").wstring() + L"/");
		CHECK(alt.Load() && alt.GetInt("L", "int", 0) == 3);
		CHECK(alt.GetFileLocation() == (root / "alt" / "main.cfg").wstring());
		cConfigFile fallback(sFile, (root / "nowhere").wstring() + L"/");
		CHECK(fallback.GetFileLocation() == sFile);
	}

	{
		std::fstream((root / "main.bin"), std::ios::in | std::ios::out | std::ios::binary).seekp(12).put('#');
		cConfigFile corrupt((root / "main.bin").wstring());
		corrupt.SetUseCRC(true);
		CHECK(corrupt.Load() == false);
		std::ofstream(root / "broken.cfg") << "<L>";
		cConfigFile broken((root / "broken.cfg").wstring());
		CHECK(broken.Load() == false);
	}

	cXmlDocumentTiny doc("Main");
	doc.CreateChildElement("Child")->SetAttribute("k", "v");
	CHECK(doc.SaveToFile((root / "doc.xml").wstring()));
	CHECK(doc.SaveToFile((root / "no_dir" / "doc.xml").wstring()) == false);
	CHECK(doc.SaveToFile(L"") == false);
	CHECK(doc.SaveToFile((root / "alt").wstring()) == false);
	CHECK(!fs::exists(root / "alt.tmp"));

	cXmlDocumentTiny loaded("Stale");
	CHECK(loaded.CreateFromFile((root / "doc.xml").wstring()));
	CHECK_EQ_STR(loaded.GetValue(), "Main");
	CHECK(loaded.GetFirstElement("Child") != NULL);
	CHECK(loaded.CreateFromFile((root / "missing.xml").wstring()) == false);
	CHECK(loaded.CreateFromString("<a>\n<b></a>") == false);
	CHECK(loaded.GetErrorRow() == 2 && loaded.GetErrorDesc().empty() == false);
	CHECK(loaded.CreateFromString("<!-- only -->") == false);
	CHECK_EQ_STR(loaded.GetErrorDesc(), "No root element");
	fs::remove_all(root);
}

int hplMain(const tString&)
{
	TestFileExtensions();
	TestFileNameAndPath();
	TestSlashHelpers();
	TestRelativePath();
	TestNumericConversions();
	TestVecParsing();
	TestMatchesWildcard();
	TestXmlTree();
	TestConfigAndXmlFiles();
	TestResourceVars();
	TestResourceBase();
	TestResourceManagerDispatch();
	TestResourceLoaderHandler();
	TestFileSearcher();

	if (gFailures > 0)
	{
		std::fprintf(stderr, "\n%d check(s) FAILED\n", gFailures);
		return 1;
	}

	std::printf("All cString checks passed.\n");
	return 0;
}
